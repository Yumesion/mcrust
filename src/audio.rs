//! Sons procéduraux (sans assets Mojang) via rodio.

use rodio::{OutputStream, OutputStreamHandle, Source};
use std::time::Duration;

pub struct Audio {
    _stream: OutputStream,
    handle: OutputStreamHandle,
}

impl Audio {
    pub fn try_new() -> Option<Self> {
        let (stream, handle) = OutputStream::try_default().ok()?;
        log::info!("Audio initialisé");
        Some(Self {
            _stream: stream,
            handle,
        })
    }

    pub fn play_beep(&self, freq: f32, ms: u64, vol: f32) {
        let src = rodio::source::SineWave::new(freq)
            .take_duration(Duration::from_millis(ms))
            .amplify(vol);
        let _ = self.handle.play_raw(src.convert_samples());
    }

    pub fn break_block(&self) {
        self.play_beep(180.0, 40, 0.15);
    }

    pub fn place_block(&self) {
        self.play_beep(320.0, 35, 0.12);
    }

    pub fn hurt(&self) {
        self.play_beep(90.0, 90, 0.22);
    }

    pub fn ui_click(&self) {
        self.play_beep(600.0, 25, 0.08);
    }

    pub fn swing(&self) {
        self.play_beep(400.0, 18, 0.05);
    }
}
