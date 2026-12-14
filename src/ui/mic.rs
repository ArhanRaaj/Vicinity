use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use std::sync::{Arc, Mutex};
use std::thread;

pub const WAVEFORM_BARS: usize = 28;

#[derive(Clone)]
pub struct MicMonitor {
    levels: Arc<Mutex<[f32; WAVEFORM_BARS]>>,
    rms: Arc<Mutex<f32>>,
}

impl MicMonitor {
    pub fn start() -> Self {
        let levels = Arc::new(Mutex::new([0.0f32; WAVEFORM_BARS]));
        let rms = Arc::new(Mutex::new(0.0f32));

        let thread_levels = Arc::clone(&levels);
        let thread_rms = Arc::clone(&rms);

        let _ = thread::Builder::new()
            .name("vicinity-mic".into())
            .spawn(move || run_mic_loop(thread_levels, thread_rms));

        Self { levels, rms }
    }

    pub fn snapshot(&self) -> ([f32; WAVEFORM_BARS], f32) {
        let bars = self.levels.lock().map(|g| *g).unwrap_or([0.0; WAVEFORM_BARS]);
        let level = self.rms.lock().map(|g| *g).unwrap_or(0.0);
        (bars, level)
    }
}

fn run_mic_loop(levels: Arc<Mutex<[f32; WAVEFORM_BARS]>>, rms: Arc<Mutex<f32>>) {
    let host = cpal::default_host();
    let Some(device) = host.default_input_device() else {
        return;
    };
    let Ok(config) = device.default_input_config() else {
        return;
    };
    let channels = config.channels().max(1) as usize;
    let stream_config: cpal::StreamConfig = config.clone().into();

    let err_fn = |_err| {};

    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &stream_config,
            move |data: &[f32], _| process_samples(data, channels, &levels, &rms),
            err_fn,
            None,
        ),
        SampleFormat::I16 => {
            let levels_c = Arc::clone(&levels);
            let rms_c = Arc::clone(&rms);
            device.build_input_stream(
                &stream_config,
                move |data: &[i16], _| {
                    let converted: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                    process_samples(&converted, channels, &levels_c, &rms_c);
                },
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let levels_c = Arc::clone(&levels);
            let rms_c = Arc::clone(&rms);
            device.build_input_stream(
                &stream_config,
                move |data: &[u16], _| {
                    let converted: Vec<f32> = data
                        .iter()
                        .map(|&s| (s as f32 - 32768.0) / 32768.0)
                        .collect();
                    process_samples(&converted, channels, &levels_c, &rms_c);
                },
                err_fn,
                None,
            )
        }
        _ => return,
    };

    let Ok(stream) = stream else {
        return;
    };
    if stream.play().is_err() {
        return;
    }

    // Keep the audio stream alive for the lifetime of the app process.
    loop {
        thread::park();
    }
}

fn process_samples(
    samples: &[f32],
    channels: usize,
    levels: &Arc<Mutex<[f32; WAVEFORM_BARS]>>,
    rms_out: &Arc<Mutex<f32>>,
) {
    if samples.is_empty() {
        return;
    }

    // Downmix to mono
    let frame_count = samples.len() / channels;
    if frame_count == 0 {
        return;
    }

    let mut mono = Vec::with_capacity(frame_count);
    for frame in samples.chunks_exact(channels) {
        mono.push(frame[0]);
    }

    // Overall RMS with gentle speech boost
    let sum_sq: f32 = mono.iter().map(|&s| s * s).sum();
    let raw_rms = (sum_sq / mono.len() as f32).sqrt();
    let boosted_rms = (raw_rms * 7.5).clamp(0.0, 1.0);

    if let Ok(mut guard) = rms_out.lock() {
        *guard = *guard * 0.65 + boosted_rms * 0.35;
    }

    // Derive 28 responsive bands using Goertzel-like windowed sub-band energy + local transient energy
    let mut target = [0.0f32; WAVEFORM_BARS];
    let n = mono.len();
    let slice_len = (n / WAVEFORM_BARS).max(1);

    for (i, slot) in target.iter_mut().enumerate() {
        let start = (i * slice_len) % n;
        let end = (start + slice_len).min(n);
        let seg = &mono[start..end];

        // Combine segment amplitude and high-frequency delta energy so bands vary naturally with voice
        let mut amp = 0.0f32;
        let mut diff = 0.0f32;
        let mut prev = seg[0];
        for &s in seg {
            amp += s * s;
            let d = s - prev;
            diff += d * d;
            prev = s;
        }
        let len = seg.len() as f32;
        let band_energy = ((amp / len).sqrt() * 0.65 + (diff / len).sqrt() * 0.55) * 8.0;

        // Bell-curve envelope matching the centered Vicinity waveform silhouette
        let center = (WAVEFORM_BARS as f32 - 1.0) * 0.5;
        let dist = (i as f32 - center) / center;
        let envelope = (1.0 - dist * dist * 0.72).max(0.22);

        *slot = (band_energy * envelope).clamp(0.0, 1.0);
    }

    if let Ok(mut guard) = levels.lock() {
        for (cur, tgt) in guard.iter_mut().zip(target.iter()) {
            if *tgt > *cur {
                *cur = *cur * 0.40 + *tgt * 0.60;
            } else {
                *cur = *cur * 0.78 + *tgt * 0.22;
            }
        }
    }
}
