use bevy::{
    app::AppExit,
    asset::RenderAssetUsages,
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings},
    camera::{RenderTarget, visibility::RenderLayers},
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::WindowFocused,
};
use septerra_core::{assets::Install, input::InputFrame, ports::VideoPlayer};
use std::{env, path::PathBuf, sync::Arc, time::Duration};

pub mod input;
mod movie;

#[derive(Resource)]
struct StartupMessage {
    text: String,
    is_movie: bool,
}

#[derive(Resource, Default)]
struct MovieUi {
    elapsed: Duration,
    frame_image: Option<Handle<Image>>,
    current_frame: Option<usize>,
    audio_entity: Option<Entity>,
}

#[derive(Resource)]
struct DesktopInput {
    adapter: input::DesktopInputAdapter,
    keyboard_focused: bool,
    frame: InputFrame,
}

fn main() {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--probe-movie") {
        let result = if args.len() == 2 {
            movie::FfmpegVideoPlayer::probe(&PathBuf::from(&args[1]))
        } else {
            Err("usage: desktop --probe-movie <external-movie-path>".into())
        };
        match result {
            Ok(summary) => println!("{summary}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }

    let (message, player, desktop_input) = match load_startup() {
        Ok(startup) => startup,
        Err(error) => {
            eprintln!("{error}");
            (
                StartupMessage {
                    text: format!("Asset load failed\n{error}\nCheck --root and required files."),
                    is_movie: false,
                },
                movie::FfmpegVideoPlayer::default(),
                input::DesktopInputAdapter::new(None, None)
                    .expect("default input profile is valid"),
            )
        }
    };
    println!("{}", message.text);

    App::new()
        .insert_resource(message)
        .insert_resource(player)
        .insert_resource(DesktopInput {
            adapter: desktop_input,
            keyboard_focused: true,
            frame: InputFrame::default(),
        })
        .init_resource::<MovieUi>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Septerra Core — Source Revival".into(),
                resolution: (640, 480).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_presentation)
        .add_systems(Update, (poll_keyboard, update_movie).chain())
        .run();
}

fn load_startup() -> Result<
    (
        StartupMessage,
        movie::FfmpegVideoPlayer,
        input::DesktopInputAdapter,
    ),
    String,
> {
    let mut args = env::args_os().skip(1);
    let mut root = None;
    let mut movie_key = None;
    while let Some(argument) = args.next() {
        if argument == "--root" {
            if root.is_some() {
                return Err("--root may be supplied only once".into());
            }
            root = Some(PathBuf::from(
                args.next().ok_or("--root requires a directory path")?,
            ));
        } else if argument == "--movie" {
            if movie_key.is_some() {
                return Err("--movie may be supplied only once".into());
            }
            movie_key = Some(
                args.next()
                    .ok_or("--movie requires a root-relative movie filename")?
                    .into_string()
                    .map_err(|_| "movie filename must be UTF-8")?,
            );
        } else {
            return Err(format!(
                "unexpected argument: {}",
                argument.to_string_lossy()
            ));
        }
    }
    let root = root.ok_or("usage: desktop --root <external-install-directory> [--movie <file>]")?;
    let install = Install::open(&root).map_err(|error| error.to_string())?;
    let desktop_input = input::DesktopInputAdapter::from_install_root(&root, None)?;
    let (first, last) = install
        .first_last_keys()
        .ok_or("index contains no records")?;
    let mut summary = format!(
        "Assets loaded\nManifest entries: {}\nIndex records: {}\nKeys: {first:#010x} … {last:#010x}",
        install.manifest.entries.len(),
        install.index.len()
    );
    let mut player = movie::FfmpegVideoPlayer::with_root(root);
    let is_movie = if let Some(movie_key) = movie_key {
        let info = player.open(&movie_key)?;
        summary.push_str(&format!(
            "\nMovie: {movie_key}\n{}×{} at {}/{} fps ({:.2}s)\nSPACE pause, LEFT/RIGHT seek 5s, ESC quit",
            info.width,
            info.height,
            info.frame_rate_num,
            info.frame_rate_den,
            info.duration.as_secs_f64()
        ));
        true
    } else {
        false
    };
    Ok((
        StartupMessage {
            text: summary,
            is_movie,
        },
        player,
        desktop_input,
    ))
}

/// Translate Bevy keyboard messages and focus changes into the normalized
/// desktop input adapter. Platform key codes remain inside this crate.
fn poll_keyboard(
    mut keyboard_events: MessageReader<KeyboardInput>,
    mut focus_events: MessageReader<WindowFocused>,
    mut desktop_input: ResMut<DesktopInput>,
) {
    for event in focus_events.read() {
        desktop_input.keyboard_focused = event.focused;
        desktop_input.adapter.set_keyboard_focus(event.focused);
    }
    for event in keyboard_events.read() {
        if !desktop_input.keyboard_focused || event.repeat {
            continue;
        }
        let pressed = event.state == ButtonState::Pressed;
        desktop_input
            .adapter
            .keyboard_event(&key_binding_name(event.key_code), pressed);
    }
    desktop_input.frame = desktop_input.adapter.advance().clone();
}

fn key_binding_name(key: KeyCode) -> String {
    let debug_name = format!("{key:?}");
    if let Some(letter) = debug_name.strip_prefix("Key")
        && letter.len() == 1
    {
        return letter.to_owned();
    }
    if let Some(digit) = debug_name.strip_prefix("Digit")
        && digit.len() == 1
    {
        return digit.to_owned();
    }
    debug_name
}

fn setup_presentation(
    mut commands: Commands,
    message: Res<StartupMessage>,
    mut images: ResMut<Assets<Image>>,
    mut audio_assets: ResMut<Assets<AudioSource>>,
    mut player: ResMut<movie::FfmpegVideoPlayer>,
    mut movie_ui: ResMut<MovieUi>,
) {
    let presentation = images.add(Image::new_target_texture(
        640,
        480,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(presentation.clone().into()),
        RenderLayers::layer(1),
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: 0,
            ..default()
        },
    ));
    commands.spawn(Sprite::from_image(presentation));

    let (text, y, font_size) = if message.is_movie {
        let info = player.info();
        let initial_frame = player.frame_at(Duration::ZERO).ok().flatten();
        if let (Some(info), Some(frame)) = (info, initial_frame) {
            let frame_image = images.add(Image::new(
                Extent3d {
                    width: info.width,
                    height: info.height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                frame,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            ));
            let scale = (640.0 / info.width as f32).min(480.0 / info.height as f32);
            commands.spawn((
                Sprite::from_image(frame_image.clone()),
                Transform::from_scale(Vec3::new(scale, scale, 1.0)),
                RenderLayers::layer(1),
            ));
            movie_ui.frame_image = Some(frame_image);
            let wav = player.wav_bytes().expect("movie audio was decoded");
            let audio = audio_assets.add(AudioSource {
                bytes: Arc::<[u8]>::from(wav),
            });
            movie_ui.audio_entity = Some(
                commands
                    .spawn((AudioPlayer::new(audio), PlaybackSettings::ONCE))
                    .id(),
            );
            (message.text.clone(), -205.0, 13.0)
        } else {
            (message.text.clone(), 0.0, 20.0)
        }
    } else {
        (message.text.clone(), 0.0, 20.0)
    };
    commands.spawn((
        Text2d::new(text),
        TextFont {
            font_size,
            ..default()
        },
        TextLayout::new_with_justify(Justify::Center),
        Transform::from_xyz(0.0, y, 2.0),
        RenderLayers::layer(1),
    ));
}

fn update_movie(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player: ResMut<movie::FfmpegVideoPlayer>,
    mut movie_ui: ResMut<MovieUi>,
    mut images: ResMut<Assets<Image>>,
    mut sinks: Query<&AudioSink>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(info) = player.info() else {
        return;
    };
    if keys.just_pressed(KeyCode::Escape) {
        if let Some(entity) = movie_ui.audio_entity
            && let Ok(sink) = sinks.get_mut(entity)
        {
            sink.stop();
        }
        player.close();
        exit.write(AppExit::Success);
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        let paused = !player.is_paused();
        player.set_paused(paused);
        info!(
            "Movie playback {}",
            if paused { "paused" } else { "resumed" }
        );
        if let Some(entity) = movie_ui.audio_entity
            && let Ok(sink) = sinks.get_mut(entity)
        {
            if paused {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
    let seek_delta = if keys.just_pressed(KeyCode::ArrowRight) {
        Some(5.0)
    } else if keys.just_pressed(KeyCode::ArrowLeft) {
        Some(-5.0)
    } else {
        None
    };
    if let Some(delta) = seek_delta {
        let target = (movie_ui.elapsed.as_secs_f64() + delta).max(0.0);
        if let Ok(position) = player.seek(Duration::from_secs_f64(target)) {
            movie_ui.elapsed = position;
            info!("Movie seek position: {:.2}s", position.as_secs_f64());
            if let Some(entity) = movie_ui.audio_entity
                && let Ok(sink) = sinks.get_mut(entity)
            {
                let _ = sink.try_seek(position);
            }
        }
    } else if !player.is_paused() {
        if let Some(entity) = movie_ui.audio_entity
            && let Ok(sink) = sinks.get_mut(entity)
        {
            movie_ui.elapsed = sink.position();
        } else {
            movie_ui.elapsed += time.delta();
        }
    }

    let fps = info.frame_rate_num as f64 / info.frame_rate_den.max(1) as f64;
    let frame_index = (movie_ui.elapsed.as_secs_f64() * fps) as usize;
    if movie_ui.current_frame != Some(frame_index) {
        let frame = player.frame_at(movie_ui.elapsed).ok().flatten();
        if let (Some(handle), Some(frame)) = (movie_ui.frame_image.clone(), frame)
            && let Some(image) = images.get_mut(&handle)
        {
            image.data = Some(frame);
            movie_ui.current_frame = Some(frame_index);
        }
    }
}
