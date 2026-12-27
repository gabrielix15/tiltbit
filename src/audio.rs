//! Original stereo score and effects, synthesized locally without audio files.
use crate::sdl;
use std::f32::consts::TAU;

const RATE: f32 = 44100.;
const BEAT: f32 = 60. / 108.;
const SCALE: [i32; 7] = [0, 2, 3, 5, 7, 9, 10]; // D Dorian
                                                // Each section lasts sixteen bars. Chords change every two bars.
const HARMONY: [[i32; 8]; 8] = [
    [0, 0, 3, 3, 5, 5, 4, 4],
    [0, 2, 3, 5, 0, 6, 3, 4],
    [5, 3, 0, 4, 5, 6, 3, 4],
    [0, 0, 6, 3, 5, 3, 4, 4],
    [3, 5, 0, 0, 2, 3, 6, 4],
    [5, 5, 3, 0, 6, 3, 4, 0],
    [0, 3, 5, 6, 0, 2, 3, 4],
    [5, 3, 0, 6, 3, 4, 0, 0],
];
const MELODY: [[i32; 16]; 8] = [
    [0, -1, 4, 3, -1, 2, -1, 4, 5, -1, 4, -1, 2, 1, -1, -1],
    [4, -1, 5, 7, -1, 6, 5, -1, 4, 2, -1, 3, 4, -1, 1, -1],
    [7, -1, 6, 5, 4, -1, 2, -1, 3, 4, -1, 5, 4, -1, 2, -1],
    [0, 2, -1, 4, -1, 5, 4, -1, 2, -1, 1, 2, 0, -1, -1, -1],
    [3, -1, 5, -1, 7, 6, -1, 5, 4, -1, 3, 2, -1, 4, -1, -1],
    [5, -1, 4, 2, -1, 3, 5, -1, 6, -1, 5, 4, 2, -1, 1, -1],
    [0, -1, 2, 4, 7, -1, 5, -1, 4, 3, -1, 2, 4, -1, 6, -1],
    [5, -1, 4, -1, 2, 1, -1, 0, 2, -1, 4, -1, 0, -1, -1, -1],
];
fn degree(d: i32) -> i32 {
    SCALE[d.rem_euclid(7) as usize] + 12 * d.div_euclid(7)
}
fn hz(note: i32) -> f32 {
    static TABLE: std::sync::OnceLock<[f32; 128]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|i| 440. * 2.0f32.powf((i as f32 - 69.) / 12.)))
        [note.clamp(0, 127) as usize]
}
fn tone(phase: f32) -> f32 {
    phase.sin() + 0.22 * (phase * 2.).sin() + 0.08 * (phase * 3.).sin()
}
struct Voice {
    phase: f32,
    hz: f32,
    age: i32,
    length: i32,
    gain: f32,
    pan: f32,
    sweep: f32,
}
pub struct Audio {
    device: u32,
    sample: u64,
    voices: Vec<Voice>,
    noise: u32,
    wind: f32,
    intensity: f32,
    delay: Vec<(f32, f32)>,
    delay_pos: usize,
    pub enabled: bool,
}
impl Audio {
    pub fn new() -> Self {
        let spec = sdl::AudioSpec {
            freq: 44100,
            format: 0x8010,
            channels: 2,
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
            noise: 0x49ac73d1,
            wind: 0.,
            intensity: 0.,
            delay: vec![(0., 0.); 14700],
            delay_pos: 0,
            enabled: true,
        }
    }
    pub fn cue(&mut self, kind: u8) {
        if !self.enabled {
            return;
        }
        let notes: &[f32] = match kind {
            0 => &[440., 659.25],
            1 => &[220., 329.63],
            2 => &[164.81, 130.81],
            3 => &[523.25, 659.25, 783.99, 1046.5],
            4 => &[392., 523.25],
            6 => &[430., 220.],
            7 => &[330., 440., 660.],
            _ => &[293.66, 440., 587.33],
        };
        for (i, &freq) in notes.iter().enumerate() {
            self.voices.push(Voice {
                phase: 0.,
                hz: freq,
                age: -(i as i32 * 1800),
                length: if kind == 6 {
                    32000
                } else if kind == 3 || kind == 7 {
                    22000
                } else {
                    9500
                },
                gain: 0.14,
                pan: (i as f32 - 1.) * 0.16,
                sweep: if kind == 6 { -0.78 } else { 0. },
            });
        }
        if self.voices.len() > 32 {
            self.voices.drain(..self.voices.len() - 32);
        }
    }
    pub fn pump(&mut self, playing: bool) {
        if self.device == 0 {
            return;
        }
        // Keep enough audio queued even when a frame takes longer than one audio block.
        for _ in 0..8 {
            if unsafe { sdl::SDL_GetQueuedAudioSize(self.device) } > 12288 {
                break;
            }
            let mut buf = [0i16; 2048];
            for frame in buf.chunks_exact_mut(2) {
                let time = self.sample as f64 / 44100.;
                let beat_pos = time / (BEAT as f64);
                // 128 bars, approximately 4 minutes 44 seconds before repetition.
                let bar = (beat_pos as usize / 4) % 128;
                let section = bar / 16;
                let chord = HARMONY[section][(bar % 16) / 2];
                let chord_t = ((beat_pos % 8.) as f32) * BEAT;
                let chord_len = 8. * BEAT;
                let pad_env =
                    ((chord_t / 0.55).min(1.) * ((chord_len - chord_t) / 0.55).min(1.)).max(0.);
                let mut l = 0.;
                let mut r = 0.;
                self.intensity += (if playing { 1. } else { 0.35 } - self.intensity) * 0.00006;
                self.noise = self.noise.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = ((self.noise >> 8) as f32 / 8388608.) - 1.;
                self.wind += 0.012 * (noise - self.wind);
                if self.enabled {
                    // Detuned sustained chord voices spread across the stereo field.
                    for (i, interval) in [0, 2, 4, 6].iter().enumerate() {
                        let f = hz(50 + degree(chord + interval));
                        let ph = TAU * f * chord_t;
                        let v = (ph.sin() + 0.24 * (ph * 1.003).sin() + 0.12 * (ph * 2.).sin())
                            * pad_env
                            * 0.023;
                        let pan = [0.18, 0.72, 0.36, 0.86][i];
                        l += v * (1. - pan);
                        r += v * pan;
                    }
                    let beat_t = (beat_pos.fract() as f32) * BEAT;
                    let bass_env = (1. - (-beat_t * 60.).exp()) * (-beat_t * 3.5).exp();
                    let bass = tone(TAU * hz(38 + degree(chord)) * beat_t) * bass_env * 0.055;
                    l += bass;
                    r += bass;
                    let step_pos = beat_pos * 2.;
                    let step = step_pos as usize;
                    let st = (step_pos.fract() as f32) * BEAT * 0.5;
                    let arp = [0, 2, 4, 6, 4, 2, 7, 4][step % 8];
                    let ae = (1. - (-st * 100.).exp()) * (-st * 11.).exp();
                    let av = tone(TAU * hz(62 + degree(chord + arp)) * st)
                        * ae
                        * (0.012 + 0.013 * self.intensity);
                    let pan = if step % 2 == 0 { 0.72 } else { 0.28 };
                    l += av * pan;
                    r += av * (1. - pan);
                    let motif = MELODY[section][step % 16];
                    if motif >= 0 && (bar % 4 != 3 || step % 4 != 3) {
                        let me = (1. - (-st * 75.).exp()) * (-st * 7.5).exp();
                        let mv = tone(TAU * hz(62 + degree(motif)) * st) * me * 0.052;
                        l += mv * 0.58;
                        r += mv * 0.42;
                    }
                    // Soft kick and high-passed noise hats enter with the game arrangement.
                    let kick = ((TAU * (48. * beat_t + 36. * (1. - (-beat_t * 22.).exp()) / 22.))
                        .sin())
                        * (-beat_t * 22.).exp()
                        * 0.055
                        * self.intensity;
                    let hat = (noise - self.wind) * (-st * 48.).exp() * 0.013 * self.intensity;
                    let air = self.wind * 0.035;
                    l += kick + hat * 0.7 + air;
                    r += kick + hat * 0.3 + air;
                    // Sparse, long-tailed tones drift through the ambient layer.
                    let cloud_t = ((beat_pos % 32.) as f32) * BEAT;
                    if cloud_t < 2.8 {
                        let f = hz(74 + degree(HARMONY[section][0] + 2));
                        let bell = (1. - (-cloud_t * 35.).exp())
                            * (-cloud_t * 1.6).exp()
                            * ((TAU * f * cloud_t).sin() + 0.3 * (TAU * f * 2.01 * cloud_t).sin())
                            * 0.025;
                        l += bell * 0.3;
                        r += bell * 0.7;
                    }
                }
                if self.enabled {
                    for voice in &mut self.voices {
                        if voice.age >= 0 && voice.age < voice.length {
                            let t = voice.age as f32 / RATE;
                            let decay = if voice.sweep < 0. { 4.5 } else { 18. };
                            let env = (1. - (-t * 400.).exp()) * (-t * decay).exp();
                            let v = voice.gain * env * tone(voice.phase);
                            l += v * (0.5 - voice.pan);
                            r += v * (0.5 + voice.pan);
                            voice.phase = (voice.phase
                                + TAU
                                    * voice.hz
                                    * (1. + voice.sweep * voice.age as f32 / voice.length as f32)
                                    / RATE)
                                % TAU;
                        }
                        voice.age += 1;
                    }
                }
                let (dl, dr) = self.delay[self.delay_pos];
                self.delay[self.delay_pos] = (l + dr * 0.30, r + dl * 0.30);
                self.delay_pos = (self.delay_pos + 1) % self.delay.len();
                if self.enabled {
                    l += dl * 0.18;
                    r += dr * 0.18;
                } else {
                    self.delay[self.delay_pos] = (0., 0.);
                }
                self.sample += 1;
                frame[0] = (l.clamp(-0.9, 0.9) * 32767.) as i16;
                frame[1] = (r.clamp(-0.9, 0.9) * 32767.) as i16;
            }
            self.voices.retain(|v| v.age < v.length);
            unsafe {
                sdl::SDL_QueueAudio(self.device, buf.as_ptr().cast(), (buf.len() * 2) as u32);
            }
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
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_covers_eight_distinct_sections() {
        assert_eq!(HARMONY.len() * 16, 128);
        assert!(HARMONY.windows(2).all(|w| w[0] != w[1]));
        assert!(MELODY.windows(2).all(|w| w[0] != w[1]));
        assert!((128. * 4. * BEAT - 284.444).abs() < 0.01);
    }
}
