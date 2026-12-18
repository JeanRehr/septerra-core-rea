use bevy::{
    app::AppExit,
    asset::RenderAssetUsages,
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings},
    camera::{RenderTarget, visibility::RenderLayers},
    input::{
        ButtonState,
        gamepad::{
            GamepadAxis, GamepadAxisChangedEvent, GamepadButton, GamepadButtonStateChangedEvent,
            GamepadConnection, GamepadConnectionEvent,
        },
        keyboard::KeyboardInput,
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::WindowFocused,
};
use bevy_gooey::{
    Activate, Cancel, Dialog, GooeyPlugins, button, dialog, heading, menu, observe, panel,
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
    gamepad: Option<Entity>,
    left_stick: septerra_core::input::Vec2,
    dpad_buttons: std::collections::BTreeSet<GamepadButton>,
    frame: InputFrame,
}

#[derive(Resource, Default)]
struct PauseUi {
    open: bool,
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
            gamepad: None,
            left_stick: septerra_core::input::Vec2::ZERO,
            dpad_buttons: Default::default(),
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
        .add_plugins(GooeyPlugins)
        .add_systems(Startup, setup_presentation)
        .add_systems(Update, (poll_gamepad, poll_keyboard, update_movie).chain())
        .init_resource::<PauseUi>()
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
    mut pause_ui: ResMut<PauseUi>,
    mut commands: Commands,
    startup: Res<StartupMessage>,
) {
    let mut open_pause = false;
    for event in focus_events.read() {
        desktop_input.keyboard_focused = event.focused;
        desktop_input.adapter.set_keyboard_focus(event.focused);
        let gamepad_active = event.focused && desktop_input.gamepad.is_some();
        desktop_input.adapter.set_gamepad_connected(gamepad_active);
        if !event.focused {
            desktop_input.left_stick = septerra_core::input::Vec2::ZERO;
            desktop_input.dpad_buttons.clear();
        }
    }
    for event in keyboard_events.read() {
        if !startup.is_movie
            && desktop_input.keyboard_focused
            && event.state == ButtonState::Pressed
            && event.key_code == KeyCode::Escape
        {
            open_pause = true;
        }
        if !desktop_input.keyboard_focused || event.repeat {
            continue;
        }
        let pressed = event.state == ButtonState::Pressed;
        desktop_input
            .adapter
            .keyboard_event(&key_binding_name(event.key_code), pressed);
    }
    desktop_input.frame = desktop_input.adapter.advance().clone();
    open_pause |= desktop_input
        .frame
        .action(septerra_core::input::GameAction::OpenGameMenu)
        .pressed;
    if open_pause && !pause_ui.open {
        open_pause_dialog(&mut commands, &mut pause_ui, &mut desktop_input);
        // The Start/Escape press that opened the modal must not reach gameplay.
        desktop_input.frame = desktop_input.adapter.advance().clone();
    }
}

fn open_pause_dialog(
    commands: &mut Commands,
    pause_ui: &mut PauseUi,
    desktop_input: &mut DesktopInput,
) {
    if pause_ui.open {
        return;
    }
    pause_ui.open = true;
    desktop_input.adapter.set_modal_capture(true);
    commands.spawn((
        dialog(),
        observe(close_pause_on_cancel),
        children![(
            panel(),
            children![
                heading("Paused"),
                (
                    menu(),
                    children![(button("Resume"), observe(close_pause_on_resume))]
                )
            ]
        )],
    ));
}

fn close_pause_on_cancel(
    cancel: On<Cancel>,
    mut commands: Commands,
    mut pause_ui: ResMut<PauseUi>,
    mut desktop_input: ResMut<DesktopInput>,
) {
    close_pause_dialog(
        cancel.entity,
        &mut commands,
        &mut pause_ui,
        &mut desktop_input,
    );
}

fn close_pause_on_resume(
    _: On<Activate>,
    mut commands: Commands,
    dialog_entity: Single<Entity, With<Dialog>>,
    mut pause_ui: ResMut<PauseUi>,
    mut desktop_input: ResMut<DesktopInput>,
) {
    close_pause_dialog(
        *dialog_entity,
        &mut commands,
        &mut pause_ui,
        &mut desktop_input,
    );
}

fn close_pause_dialog(
    entity: Entity,
    commands: &mut Commands,
    pause_ui: &mut PauseUi,
    desktop_input: &mut DesktopInput,
) {
    commands.entity(entity).despawn();
    pause_ui.open = false;
    desktop_input.adapter.set_modal_capture(false);
}

/// Select one connected controller and translate Bevy's gilrs-backed events
/// into the adapter's stable, device-independent binding names.
fn poll_gamepad(
    mut connections: MessageReader<GamepadConnectionEvent>,
    mut buttons: MessageReader<GamepadButtonStateChangedEvent>,
    mut axes: MessageReader<GamepadAxisChangedEvent>,
    mut desktop_input: ResMut<DesktopInput>,
) {
    for event in connections.read() {
        match event.connection {
            GamepadConnection::Connected { .. } if desktop_input.gamepad.is_none() => {
                desktop_input.gamepad = Some(event.gamepad);
                let active = desktop_input.keyboard_focused;
                desktop_input.adapter.set_gamepad_connected(active);
            }
            GamepadConnection::Disconnected if desktop_input.gamepad == Some(event.gamepad) => {
                desktop_input.gamepad = None;
                desktop_input.left_stick = septerra_core::input::Vec2::ZERO;
                desktop_input.dpad_buttons.clear();
                desktop_input.adapter.set_gamepad_connected(false);
            }
            _ => {}
        }
    }

    let Some(selected) = desktop_input.gamepad else {
        return;
    };
    for event in buttons.read().filter(|event| event.entity == selected) {
        let binding = gamepad_button_name(event.button);
        if let Some(binding) = binding {
            desktop_input
                .adapter
                .gamepad_button_event(binding, event.state == ButtonState::Pressed);
        }
        match event.button {
            GamepadButton::DPadUp
            | GamepadButton::DPadDown
            | GamepadButton::DPadLeft
            | GamepadButton::DPadRight => {
                if event.state == ButtonState::Pressed {
                    desktop_input.dpad_buttons.insert(event.button);
                } else {
                    desktop_input.dpad_buttons.remove(&event.button);
                }
            }
            _ => {}
        }
    }
    for event in axes.read().filter(|event| event.entity == selected) {
        match event.axis {
            GamepadAxis::LeftStickX => desktop_input.left_stick.x = event.value,
            GamepadAxis::LeftStickY => desktop_input.left_stick.y = -event.value,
            _ => {}
        }
    }
    let dpad = septerra_core::input::Vec2 {
        x: desktop_input
            .dpad_buttons
            .contains(&GamepadButton::DPadRight) as u8 as f32
            - desktop_input
                .dpad_buttons
                .contains(&GamepadButton::DPadLeft) as u8 as f32,
        y: desktop_input
            .dpad_buttons
            .contains(&GamepadButton::DPadDown) as u8 as f32
            - desktop_input.dpad_buttons.contains(&GamepadButton::DPadUp) as u8 as f32,
    };
    let stick = desktop_input.left_stick;
    desktop_input.adapter.set_gamepad_movement(stick, dpad);
}

fn gamepad_button_name(button: GamepadButton) -> Option<&'static str> {
    Some(match button {
        GamepadButton::South => "South",
        GamepadButton::East => "East",
        GamepadButton::West => "West",
        GamepadButton::North => "North",
        GamepadButton::LeftTrigger => "LeftBumper",
        GamepadButton::RightTrigger => "RightBumper",
        GamepadButton::LeftTrigger2 => "LeftTrigger",
        GamepadButton::RightTrigger2 => "RightTrigger",
        GamepadButton::Start => "Start",
        GamepadButton::Select => "Back",
        GamepadButton::DPadUp => "DPadUp",
        GamepadButton::DPadDown => "DPadDown",
        GamepadButton::DPadLeft => "DPadLeft",
        GamepadButton::DPadRight => "DPadRight",
        _ => return None,
    })
}

#[cfg(test)]
mod input_tests {
    use super::gamepad_button_name;
    use bevy::input::gamepad::GamepadButton;

    #[test]
    fn bevy_gamepad_buttons_map_to_approved_logical_bindings() {
        let cases = [
            (GamepadButton::South, "South"),
            (GamepadButton::East, "East"),
            (GamepadButton::West, "West"),
            (GamepadButton::North, "North"),
            (GamepadButton::LeftTrigger, "LeftBumper"),
            (GamepadButton::RightTrigger, "RightBumper"),
            (GamepadButton::LeftTrigger2, "LeftTrigger"),
            (GamepadButton::RightTrigger2, "RightTrigger"),
            (GamepadButton::Start, "Start"),
            (GamepadButton::Select, "Back"),
        ];
        for (button, expected) in cases {
            assert_eq!(gamepad_button_name(button), Some(expected));
        }
    }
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
            font_size: FontSize::Px(font_size),
            ..default()
        },
        TextLayout::justify(Justify::Center),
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
    pause_ui: Res<PauseUi>,
) {
    if pause_ui.open {
        return;
    }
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
            && let Some(mut image) = images.get_mut(&handle)
        {
            image.data = Some(frame);
            movie_ui.current_frame = Some(frame_index);
        }
    }
}
