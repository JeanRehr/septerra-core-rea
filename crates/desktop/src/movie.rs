use bevy::prelude::Resource;
use ffmpeg::{media::Type, util::frame};
use ffmpeg_next as ffmpeg;
use septerra_core::{
    filesystem::FileSystem,
    ports::{PcmAudio, VideoInfo, VideoPlayer},
};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, mpsc},
    thread::JoinHandle,
    time::Duration,
};

const TARGET_AUDIO_RATE: u32 = 44_100;
const TARGET_AUDIO_CHANNELS: u16 = 2;
const MAX_DECODED_AUDIO_BYTES: usize = 128 * 1024 * 1024;

#[derive(Resource, Default)]
pub struct FfmpegVideoPlayer {
    root: PathBuf,
    decoded: Option<DecodedMovie>,
    stream: Mutex<Option<VideoStreamHandle>>,
    position: Duration,
    paused: bool,
}

struct DecodedMovie {
    info: VideoInfo,
    audio: PcmAudio,
    wav: Vec<u8>,
}

struct VideoStream {
    input: ffmpeg::format::context::Input,
    decoder: ffmpeg::decoder::Video,
    scaler: ffmpeg::software::scaling::Context,
    stream_index: usize,
    time_base_num: i32,
    time_base_den: i32,
    info: VideoInfo,
    eof_sent: bool,
    last_frame: Option<(Duration, Vec<u8>)>,
}

enum VideoCommand {
    FrameAt(Duration),
    Seek(Duration),
    Close,
}

enum VideoResponse {
    Frame(Result<Option<Vec<u8>>, String>),
    Seek(Result<(), String>),
}

struct VideoStreamHandle {
    commands: mpsc::Sender<VideoCommand>,
    responses: mpsc::Receiver<VideoResponse>,
    worker: Option<JoinHandle<()>>,
}

impl VideoStreamHandle {
    fn open(path: PathBuf, duration: Duration) -> Result<(Self, VideoInfo), String> {
        let (command_tx, command_rx) = mpsc::channel();
        let (response_tx, response_rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let worker = std::thread::Builder::new()
            .name("septerra-movie-decoder".into())
            .spawn(move || {
                let mut stream = match VideoStream::open(&path, duration) {
                    Ok(stream) => {
                        if ready_tx.send(Ok(stream.info)).is_err() {
                            return;
                        }
                        stream
                    }
                    Err(error) => {
                        let _ = ready_tx.send(Err(error));
                        return;
                    }
                };
                while let Ok(command) = command_rx.recv() {
                    match command {
                        VideoCommand::FrameAt(position) => {
                            if response_tx
                                .send(VideoResponse::Frame(stream.frame_for(position)))
                                .is_err()
                            {
                                break;
                            }
                        }
                        VideoCommand::Seek(position) => {
                            if response_tx
                                .send(VideoResponse::Seek(stream.seek(position)))
                                .is_err()
                            {
                                break;
                            }
                        }
                        VideoCommand::Close => break,
                    }
                }
            })
            .map_err(|error| format!("cannot start video decoder thread: {error}"))?;
        let info = ready_rx
            .recv()
            .map_err(|_| "video decoder thread stopped during startup".to_owned())??;
        Ok((
            Self {
                commands: command_tx,
                responses: response_rx,
                worker: Some(worker),
            },
            info,
        ))
    }

    fn frame_at(&self, position: Duration) -> Result<Option<Vec<u8>>, String> {
        self.commands
            .send(VideoCommand::FrameAt(position))
            .map_err(|_| "video decoder thread stopped".to_owned())?;
        match self.responses.recv() {
            Ok(VideoResponse::Frame(result)) => result,
            _ => Err("video decoder returned an unexpected response".into()),
        }
    }

    fn seek(&self, position: Duration) -> Result<(), String> {
        self.commands
            .send(VideoCommand::Seek(position))
            .map_err(|_| "video decoder thread stopped".to_owned())?;
        match self.responses.recv() {
            Ok(VideoResponse::Seek(result)) => result,
            _ => Err("video decoder returned an unexpected response".into()),
        }
    }

    fn close(&mut self) {
        let _ = self.commands.send(VideoCommand::Close);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl FfmpegVideoPlayer {
    pub fn with_root(root: PathBuf) -> Self {
        Self {
            root,
            ..Default::default()
        }
    }

    pub fn wav_bytes(&self) -> Option<&[u8]> {
        self.decoded.as_ref().map(|movie| movie.wav.as_slice())
    }

    pub fn probe(path: &Path) -> Result<String, String> {
        let root = path
            .parent()
            .ok_or("movie path has no parent directory")?
            .to_path_buf();
        let source = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("movie filename is not valid UTF-8")?;
        let mut player = Self::with_root(root);
        let info = player.open(source)?;
        let audio = player.audio().ok_or("movie has no decoded audio track")?;
        let (sample_rate, channels) = (audio.sample_rate, audio.channels);
        let frame = player
            .frame_at(Duration::ZERO)?
            .ok_or("movie did not decode a video frame")?;
        Ok(format!(
            "Decoded movie: video={}x{} RGBA frame ({} bytes) at {}/{} fps, audio={} Hz {} channels, duration {:.2}s",
            info.width,
            info.height,
            frame.len(),
            info.frame_rate_num,
            info.frame_rate_den,
            sample_rate,
            channels,
            info.duration.as_secs_f64(),
        ))
    }

    fn resolve(&self, source: &str) -> Result<PathBuf, String> {
        FileSystem::new(&self.root)
            .resolve(source)
            .map_err(|error| format!("cannot resolve movie '{source}': {error}"))
    }

    fn decode_audio(path: &Path) -> Result<(Duration, PcmAudio), String> {
        ffmpeg::init().map_err(|error| format!("FFmpeg initialization failed: {error}"))?;
        let mut input = ffmpeg::format::input(path)
            .map_err(|error| format!("cannot open movie '{}': {error}", path.display()))?;
        let duration = Duration::from_micros(input.duration().max(0) as u64);
        let audio_index = input
            .streams()
            .best(Type::Audio)
            .ok_or("movie has no audio stream")?
            .index();
        let (mut decoder, mut resampler) = {
            let stream = input
                .streams()
                .best(Type::Audio)
                .ok_or("movie has no audio stream")?;
            let decoder = ffmpeg::codec::context::Context::from_parameters(stream.parameters())
                .and_then(|context| context.decoder().audio())
                .map_err(|error| format!("cannot initialize audio decoder: {error}"))?;
            (decoder, None)
        };
        let mut output = Vec::new();
        let mut decoded_frame = frame::audio::Audio::empty();
        for (stream, packet) in input.packets() {
            if stream.index() != audio_index {
                continue;
            }
            decoder
                .send_packet(&packet)
                .map_err(|error| format!("audio decode failed: {error}"))?;
            while decoder.receive_frame(&mut decoded_frame).is_ok() {
                append_resampled_audio(&decoded_frame, &mut resampler, &mut output)?;
                if output.len() > MAX_DECODED_AUDIO_BYTES {
                    return Err("decoded movie audio exceeds the 128 MiB memory limit".into());
                }
            }
        }
        decoder
            .send_eof()
            .map_err(|error| format!("audio decoder flush failed: {error}"))?;
        while decoder.receive_frame(&mut decoded_frame).is_ok() {
            append_resampled_audio(&decoded_frame, &mut resampler, &mut output)?;
        }
        if let Some(resampler) = &mut resampler {
            loop {
                let mut converted = frame::audio::Audio::empty();
                if resampler
                    .flush(&mut converted)
                    .map_err(|error| format!("audio resampler flush failed: {error}"))?
                    .is_none()
                {
                    break;
                }
                append_pcm_frame(&converted, &mut output);
            }
        }
        if output.is_empty() {
            return Err("movie audio stream decoded no samples".into());
        }
        Ok((
            duration,
            PcmAudio {
                sample_rate: TARGET_AUDIO_RATE,
                channels: TARGET_AUDIO_CHANNELS,
                samples: output,
            },
        ))
    }
}

impl VideoStream {
    fn open(path: &Path, duration: Duration) -> Result<Self, String> {
        let input = ffmpeg::format::input(path)
            .map_err(|error| format!("cannot open movie video '{}': {error}", path.display()))?;
        let (stream_index, time_base_num, time_base_den, rate_num, rate_den, decoder) = {
            let stream = input
                .streams()
                .best(Type::Video)
                .ok_or("movie has no video stream")?;
            let time_base = stream.time_base();
            let rate = stream.avg_frame_rate();
            let decoder = ffmpeg::codec::context::Context::from_parameters(stream.parameters())
                .and_then(|context| context.decoder().video())
                .map_err(|error| format!("cannot initialize video decoder: {error}"))?;
            (
                stream.index(),
                time_base.numerator(),
                time_base.denominator().max(1),
                u32::try_from(rate.numerator()).unwrap_or(1).max(1),
                u32::try_from(rate.denominator()).unwrap_or(1).max(1),
                decoder,
            )
        };
        let width = decoder.width();
        let height = decoder.height();
        if width == 0 || height == 0 {
            return Err("movie reports an empty video frame size".into());
        }
        let scaler = ffmpeg::software::scaling::Context::get(
            decoder.format(),
            width,
            height,
            ffmpeg::format::Pixel::RGBA,
            width,
            height,
            ffmpeg::software::scaling::flag::Flags::BILINEAR,
        )
        .map_err(|error| format!("cannot prepare movie frame converter: {error}"))?;
        Ok(Self {
            input,
            decoder,
            scaler,
            stream_index,
            time_base_num,
            time_base_den,
            info: VideoInfo {
                width,
                height,
                frame_rate_num: rate_num,
                frame_rate_den: rate_den,
                duration,
            },
            eof_sent: false,
            last_frame: None,
        })
    }

    fn seek(&mut self, position: Duration) -> Result<(), String> {
        let timestamp = position.as_micros().min(i64::MAX as u128) as i64;
        self.input
            .seek(timestamp, ..timestamp)
            .map_err(|error| format!("movie seek failed: {error}"))?;
        self.decoder.flush();
        self.eof_sent = false;
        self.last_frame = None;
        Ok(())
    }

    fn frame_for(&mut self, position: Duration) -> Result<Option<Vec<u8>>, String> {
        if self
            .last_frame
            .as_ref()
            .is_some_and(|(time, _)| *time > position)
        {
            self.seek(position)?;
        }
        loop {
            if self
                .last_frame
                .as_ref()
                .is_some_and(|(time, _)| *time >= position)
            {
                return Ok(self.last_frame.as_ref().map(|(_, pixels)| pixels.clone()));
            }
            let Some(frame) = self.next_frame()? else {
                return Ok(self.last_frame.as_ref().map(|(_, pixels)| pixels.clone()));
            };
            self.last_frame = Some(frame);
        }
    }

    fn next_frame(&mut self) -> Result<Option<(Duration, Vec<u8>)>, String> {
        let mut decoded = frame::video::Video::empty();
        loop {
            if self.decoder.receive_frame(&mut decoded).is_ok() {
                let pts = decoded.timestamp().or_else(|| decoded.pts()).unwrap_or(0);
                let seconds = pts as f64 * self.time_base_num as f64 / self.time_base_den as f64;
                let time = Duration::from_secs_f64(seconds.max(0.0));
                let mut rgba = frame::video::Video::empty();
                self.scaler
                    .run(&decoded, &mut rgba)
                    .map_err(|error| format!("video frame conversion failed: {error}"))?;
                let row_bytes = self.info.width as usize * 4;
                let stride = rgba.stride(0);
                let data = rgba.data(0);
                let mut pixels = Vec::with_capacity(row_bytes * self.info.height as usize);
                for row in 0..self.info.height as usize {
                    let start = row * stride;
                    pixels.extend_from_slice(&data[start..start + row_bytes]);
                }
                return Ok(Some((time, pixels)));
            }
            if self.eof_sent {
                return Ok(None);
            }
            let packet = self
                .input
                .packets()
                .find(|(stream, _)| stream.index() == self.stream_index)
                .map(|(_, packet)| packet);
            if let Some(packet) = packet {
                self.decoder
                    .send_packet(&packet)
                    .map_err(|error| format!("video decode failed: {error}"))?;
            } else {
                self.decoder
                    .send_eof()
                    .map_err(|error| format!("video decoder flush failed: {error}"))?;
                self.eof_sent = true;
            }
        }
    }
}

fn append_resampled_audio(
    decoded: &frame::audio::Audio,
    resampler: &mut Option<ffmpeg::software::resampling::Context>,
    output: &mut Vec<u8>,
) -> Result<(), String> {
    if decoded.format() == ffmpeg::format::Sample::I16(ffmpeg::format::sample::Type::Planar)
        && decoded.rate() == TARGET_AUDIO_RATE
        && decoded.channels() == TARGET_AUDIO_CHANNELS
    {
        let plane_bytes = decoded.samples() * 2;
        let left = &decoded.data(0)[..plane_bytes];
        let right = &decoded.data(1)[..plane_bytes];
        for (left_sample, right_sample) in left.chunks_exact(2).zip(right.chunks_exact(2)) {
            output.extend_from_slice(left_sample);
            output.extend_from_slice(right_sample);
        }
        return Ok(());
    }

    let decoded_layout = decoded.channel_layout();
    let layout = if !decoded_layout.is_empty() {
        decoded_layout
    } else if decoded.channels() == 1 {
        ffmpeg::ChannelLayout::MONO
    } else if decoded.channels() == 2 {
        ffmpeg::ChannelLayout::STEREO
    } else {
        return Err(format!(
            "audio frame has unsupported channel count {}",
            decoded.channels()
        ));
    };
    let format = decoded.format();
    let rate = decoded.rate();
    let needs_context = resampler.as_ref().is_none_or(|context| {
        context.input().format != format
            || context.input().channel_layout != layout
            || context.input().rate != rate
    });
    if needs_context {
        *resampler = Some(
            ffmpeg::software::resampling::Context::get(
                format,
                layout,
                rate,
                ffmpeg::format::Sample::I16(ffmpeg::format::sample::Type::Packed),
                ffmpeg::ChannelLayout::STEREO,
                TARGET_AUDIO_RATE,
            )
            .map_err(|error| format!("cannot prepare movie audio converter: {error}"))?,
        );
    }
    let mut converted = frame::audio::Audio::empty();
    resampler
        .as_mut()
        .expect("resampler context initialized")
        .run(decoded, &mut converted)
        .map_err(|error| format!("audio frame conversion failed: {error}"))?;
    append_pcm_frame(&converted, output);
    Ok(())
}

fn append_pcm_frame(frame: &frame::audio::Audio, output: &mut Vec<u8>) {
    let byte_count = frame.samples() * TARGET_AUDIO_CHANNELS as usize * 2;
    output.extend_from_slice(&frame.data(0)[..byte_count]);
}

impl VideoPlayer for FfmpegVideoPlayer {
    type Frame = Vec<u8>;
    type Error = String;

    fn open(&mut self, source: &str) -> Result<VideoInfo, Self::Error> {
        let path = self.resolve(source)?;
        let (duration, audio) = Self::decode_audio(&path)?;
        let (stream, info) = VideoStreamHandle::open(path, duration)?;
        self.decoded = Some(DecodedMovie {
            info,
            wav: wav_pcm(&audio)?,
            audio,
        });
        self.stream = Mutex::new(Some(stream));
        self.position = Duration::ZERO;
        self.paused = false;
        Ok(info)
    }

    fn info(&self) -> Option<VideoInfo> {
        self.decoded.as_ref().map(|movie| movie.info)
    }

    fn frame_at(&mut self, position: Duration) -> Result<Option<Self::Frame>, Self::Error> {
        let mut stream = self
            .stream
            .lock()
            .map_err(|_| "video decoder lock is poisoned".to_owned())?;
        stream
            .as_mut()
            .ok_or("no movie is open")?
            .frame_at(position)
    }

    fn audio(&self) -> Option<&PcmAudio> {
        self.decoded.as_ref().map(|movie| &movie.audio)
    }

    fn seek(&mut self, position: Duration) -> Result<Duration, Self::Error> {
        let info = self.info().ok_or("no movie is open")?;
        let position = position.min(info.duration);
        self.stream
            .lock()
            .map_err(|_| "video decoder lock is poisoned".to_owned())?
            .as_mut()
            .ok_or("no movie is open")?
            .seek(position)?;
        self.position = position;
        Ok(position)
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    fn is_paused(&self) -> bool {
        self.paused
    }

    fn close(&mut self) {
        self.decoded = None;
        if let Ok(mut stream) = self.stream.lock() {
            if let Some(mut stream) = stream.take() {
                stream.close();
            }
        }
        self.position = Duration::ZERO;
        self.paused = true;
    }
}

fn wav_pcm(audio: &PcmAudio) -> Result<Vec<u8>, String> {
    let data_len = u32::try_from(audio.samples.len())
        .map_err(|_| "decoded audio is too large for a WAV source")?;
    let riff_len = data_len
        .checked_add(36)
        .ok_or("decoded audio is too large for a WAV source")?;
    let byte_rate = audio
        .sample_rate
        .checked_mul(audio.channels as u32)
        .and_then(|rate| rate.checked_mul(2))
        .ok_or("decoded audio format overflows WAV fields")?;
    let block_align = audio
        .channels
        .checked_mul(2)
        .ok_or("invalid audio channels")?;
    let mut wav = Vec::with_capacity(audio.samples.len() + 44);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_len.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&audio.channels.to_le_bytes());
    wav.extend_from_slice(&audio.sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    wav.extend_from_slice(&audio.samples);
    Ok(wav)
}
