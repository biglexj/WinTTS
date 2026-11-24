use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample, Stream};
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

struct PlaybackShared {
    samples: Vec<f32>,
    channels: usize,
    cursor_frames: AtomicUsize,
    total_frames: usize,
    paused: AtomicBool,
    stopped: AtomicBool,
    finished: AtomicBool,
    volume_bits: AtomicU32,
}

pub struct AudioPlayer {
    shared: Option<Arc<PlaybackShared>>,
    _stream: Option<Stream>,
}

impl Default for AudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPlayer {
    pub fn new() -> Self {
        Self {
            shared: None,
            _stream: None,
        }
    }

    pub fn play_wav_file(&mut self, path: &str, volume: i32) -> Result<(), String> {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("No se pudo leer el audio '{path}': {e}"))?;
        self.play_wav_bytes(&bytes, volume)
    }

    pub fn play_wav_bytes(&mut self, bytes: &[u8], volume: i32) -> Result<(), String> {
        self.stop();

        let (samples, spec) = decode_wav(bytes)?;
        if samples.is_empty() {
            return Err("El audio generado está vacío.".to_string());
        }

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("No se encontró un dispositivo de salida de audio.")?;
        let supported = device
            .default_output_config()
            .map_err(|e| format!("No se pudo consultar la configuración de audio: {e}"))?;

        let out_channels = supported.channels() as usize;
        let out_rate = supported.sample_rate().0;
        let resampled = resample_interleaved(
            &samples,
            spec.channels as usize,
            spec.sample_rate,
            out_channels,
            out_rate,
        );

        let total_frames = resampled.len() / out_channels.max(1);
        let vol = (volume as f32 / 100.0).clamp(0.0, 1.0);
        let shared = Arc::new(PlaybackShared {
            samples: resampled,
            channels: out_channels.max(1),
            cursor_frames: AtomicUsize::new(0),
            total_frames,
            paused: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            volume_bits: AtomicU32::new(vol.to_bits()),
        });

        let config = supported.config();
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => build_stream::<f32>(&device, &config, shared.clone())?,
            cpal::SampleFormat::I16 => build_stream::<i16>(&device, &config, shared.clone())?,
            cpal::SampleFormat::U16 => build_stream::<u16>(&device, &config, shared.clone())?,
            other => return Err(format!("Formato de salida de audio no soportado: {other:?}")),
        };

        stream
            .play()
            .map_err(|e| format!("No se pudo iniciar la reproducción: {e}"))?;

        self.shared = Some(shared);
        self._stream = Some(stream);
        Ok(())
    }

    pub fn pause(&self) {
        if let Some(shared) = &self.shared {
            shared.paused.store(true, Ordering::Relaxed);
        }
    }

    pub fn resume(&self) {
        if let Some(shared) = &self.shared {
            shared.paused.store(false, Ordering::Relaxed);
        }
    }

    pub fn stop(&mut self) {
        if let Some(shared) = &self.shared {
            shared.stopped.store(true, Ordering::Relaxed);
        }
        self._stream = None;
        self.shared = None;
    }

    pub fn set_volume(&self, volume: i32) {
        if let Some(shared) = &self.shared {
            let vol = (volume as f32 / 100.0).clamp(0.0, 1.0);
            shared.volume_bits.store(vol.to_bits(), Ordering::Relaxed);
        }
    }

    /// Devuelve `(progreso_0_100, finalizado)`.
    pub fn poll_progress(&mut self) -> Option<(u8, bool)> {
        let shared = self.shared.as_ref()?;
        let total = shared.total_frames.max(1);
        let cursor = shared.cursor_frames.load(Ordering::Relaxed).min(total);
        let percent = ((cursor as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8;
        let finished = shared.finished.load(Ordering::Relaxed);
        if finished {
            self._stream = None;
            self.shared = None;
        }
        Some((percent, finished))
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    shared: Arc<PlaybackShared>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| write_frames(data, &shared),
            |err| eprintln!("Error de audio cpal: {err}"),
            None,
        )
        .map_err(|e| format!("No se pudo abrir el flujo de audio: {e}"))
}

fn write_frames<T>(output: &mut [T], shared: &PlaybackShared)
where
    T: Sample + FromSample<f32>,
{
    if shared.stopped.load(Ordering::Relaxed)
        || shared.paused.load(Ordering::Relaxed)
        || shared.finished.load(Ordering::Relaxed)
    {
        for sample in output.iter_mut() {
            *sample = T::from_sample(0.0);
        }
        return;
    }

    let channels = shared.channels;
    let frames_requested = output.len() / channels;
    let start_frame = shared.cursor_frames.load(Ordering::Relaxed);
    let volume = f32::from_bits(shared.volume_bits.load(Ordering::Relaxed));

    let available_frames = shared.total_frames.saturating_sub(start_frame);
    let frames_to_copy = frames_requested.min(available_frames);

    for f in 0..frames_to_copy {
        let src_base = (start_frame + f) * channels;
        let dst_base = f * channels;
        for c in 0..channels {
            let v = (shared.samples[src_base + c] * volume).clamp(-1.0, 1.0);
            output[dst_base + c] = T::from_sample(v);
        }
    }

    for sample in output[frames_to_copy * channels..].iter_mut() {
        *sample = T::from_sample(0.0);
    }

    let next_frame = start_frame + frames_to_copy;
    shared.cursor_frames.store(next_frame, Ordering::Relaxed);
    if next_frame >= shared.total_frames {
        shared.finished.store(true, Ordering::Relaxed);
    }
}

fn decode_wav(bytes: &[u8]) -> Result<(Vec<f32>, hound::WavSpec), String> {
    let mut reader = hound::WavReader::new(Cursor::new(bytes))
        .map_err(|e| format!("El audio generado no es un WAV válido: {e}"))?;
    let spec = reader.spec();
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<Vec<f32>, _>>()
            .map_err(|e| format!("Error leyendo muestras WAV: {e}"))?,
        hound::SampleFormat::Int => {
            let max = (1_i64 << (spec.bits_per_sample.saturating_sub(1).min(30))) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| (v as f32) / max))
                .collect::<Result<Vec<f32>, _>>()
                .map_err(|e| format!("Error leyendo muestras PCM: {e}"))?
        }
    };
    Ok((samples, spec))
}

fn resample_interleaved(
    samples: &[f32],
    in_channels: usize,
    in_rate: u32,
    out_channels: usize,
    out_rate: u32,
) -> Vec<f32> {
    let in_ch = in_channels.max(1);
    let out_ch = out_channels.max(1);
    let in_frames = samples.len() / in_ch;
    if in_frames == 0 {
        return Vec::new();
    }
    if in_rate == out_rate && in_ch == out_ch {
        return samples.to_vec();
    }

    let out_frames = ((in_frames as f64) * (out_rate as f64) / (in_rate.max(1) as f64))
        .ceil()
        .max(1.0) as usize;
    let mut out = Vec::with_capacity(out_frames * out_ch);

    for f in 0..out_frames {
        let src_pos = (f as f64) * (in_rate as f64) / (out_rate.max(1) as f64);
        let idx0 = (src_pos.floor() as usize).min(in_frames - 1);
        let idx1 = (idx0 + 1).min(in_frames - 1);
        let frac = (src_pos - idx0 as f64) as f32;

        for c in 0..out_ch {
            let src_c = c.min(in_ch - 1);
            let s0 = samples[idx0 * in_ch + src_c];
            let s1 = samples[idx1 * in_ch + src_c];
            out.push(s0 + (s1 - s0) * frac);
        }
    }

    out
}
