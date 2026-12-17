use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub frame_rate_num: u32,
    pub frame_rate_den: u32,
    pub duration: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmAudio {
    pub sample_rate: u32,
    pub channels: u16,
    /// Interleaved signed 16-bit little-endian samples.
    pub samples: Vec<u8>,
}

/// Platform-neutral decoded movie controls. The source is an opaque asset key;
/// adapters decide how it maps to a user-selected external asset root.
pub trait VideoPlayer {
    type Frame;
    type Error;

    fn open(&mut self, source: &str) -> Result<VideoInfo, Self::Error>;
    fn info(&self) -> Option<VideoInfo>;
    fn frame_at(&mut self, position: Duration) -> Result<Option<Self::Frame>, Self::Error>;
    fn audio(&self) -> Option<&PcmAudio>;
    fn seek(&mut self, position: Duration) -> Result<Duration, Self::Error>;
    fn set_paused(&mut self, paused: bool);
    fn is_paused(&self) -> bool;
    fn close(&mut self);
}
