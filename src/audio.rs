//! Original, real-time synthesized score and effects. No external audio assets.
use crate::sdl;
use std::f32::consts::TAU;

struct Voice {
    phase: f32,
    hz: f32,
    age: u32,
    length: u32,
    gain: f32,
}
pub struct Audio {
    device: u32,
    sample: u64,
    voices: Vec<Voice>,
    pub enabled: bool,
}
impl Audio {
    pub fn new() -> Self {
        let spec = sdl::AudioSpec {
            freq: 44100,
            format: 0x8010,
            channels: 1,
            silence: 0,
            samples: 1024,
            padding: 0,
            size: 0,
            callback: None,
            userdata: std::ptr::null_mut(),
        };
        let device = unsafe {
            sdl::SDL_OpenAudioDevice(std::ptr::null(), 0, &spec, std::ptr::null_mut(), 0)
        };
        if device != 0 {
            unsafe {
                sdl::SDL_PauseAudioDevice(device, 0);
            }
        }
        Self {
            device,
            sample: 0,
            voices: Vec::new(),
            enabled: true,
        }
    }
    pub fn cue(&mut self, kind: u8) {
        let notes: &[f32] = match kind {
            0 => &[440.0, 659.25],
            1 => &[220.0, 329.63],
            2 => &[164.81, 130.81],
            3 => &[523.25, 659.25, 783.99, 1046.5],
            _ => &[392.0, 523.25],
        };
        if !self.enabled {
            return;
        }
        for (i, &hz) in notes.iter().enumerate() {
            self.voices.push(Voice {
                phase: 0.0,
                hz,
                age: 0u32.wrapping_sub(i as u32 * 2200),
                length: 9500,
                gain: 0.15,
            });
        }
    }
    pub fn pump(&mut self, playing: bool) {
        if self.device == 0 || unsafe { sdl::SDL_GetQueuedAudioSize(self.device) } > 4096 {
            return;
        }
        let mut buf = [0i16; 1024];
        let scale = [0, 7, 10, 14, 12, 7, 3, 10, 0, 5, 12, 15, 10, 7, 5, 3];
        for out in &mut buf {
            let t = self.sample as f32 / 44100.0;
            let beat = (self.sample / 11025) as usize;
            let local = (self.sample % 11025) as f32 / 44100.0;
            let hz = 164.8138 * 2.0f32.powf(scale[beat % 16] as f32 / 12.0);
            let env = (1.0 - (-local * 60.0).exp()) * (-local * 12.0).exp();
            let bass = 110.0 * 2.0f32.powf([0.0, -2.0, 3.0, -5.0][(beat / 8) % 4] / 12.0);
            let mut v = if self.enabled {
                let level = if playing { 0.045 } else { 0.075 };
                level * env * ((TAU * hz * local).sin() + 0.22 * (TAU * hz * 2.0 * local).sin())
                    + 0.025 * (TAU * bass * t).sin() * (0.6 + 0.4 * (TAU * 0.3 * t).sin())
            } else {
                0.0
            };
            for voice in &mut self.voices {
                if voice.age < voice.length {
                    let a = voice.age as f32 / 44100.0;
                    let e = (1.0 - (-a * 400.0).exp()) * (-a * 18.0).exp();
                    v += voice.gain * e * (voice.phase.sin() + 0.24 * (voice.phase * 2.0).sin());
                    voice.phase = (voice.phase + TAU * voice.hz / 44100.0) % TAU;
                }
                voice.age = voice.age.wrapping_add(1);
            }
            self.voices
                .retain(|v| v.age < v.length || v.age > u32::MAX - 10000);
            *out = (v.clamp(-0.9, 0.9) * 32767.0) as i16;
            self.sample += 1;
        }
        unsafe {
            sdl::SDL_QueueAudio(self.device, buf.as_ptr().cast(), (buf.len() * 2) as u32);
        }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        if self.device != 0 {
            unsafe {
                sdl::SDL_CloseAudioDevice(self.device);
            }
        }
    }
}
