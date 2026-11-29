//! Sinal de teste para medir a latência acústica de uma saída: uma varredura de frequência
//! curta que a saída toca por cima do que estiver tocando, e a busca dela numa gravação (de um
//! microfone, por exemplo).
//!
//! A varredura é boa para isso: a correlação dela com a gravação tem um pico estreito no ponto
//! em que ela começa, mesmo com ruído, música ou eco no ambiente.

use std::f64::consts::PI;
use std::sync::LazyLock;

use crate::audio::SAMPLE_RATE;

/// Duração da varredura.
pub const PROBE_MS: u32 = 120;
const START_HZ: f64 = 400.0;
const END_HZ: f64 = 6_000.0;
/// Volume do sinal (0–1). Soma ao que estiver tocando.
const AMPLITUDE: f64 = 0.3;
/// Bordas suaves (sem estalo no começo e no fim).
const FADE_MS: f64 = 5.0;

static SIGNAL: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let n = (PROBE_MS * SAMPLE_RATE / 1000) as usize;
    let rate = SAMPLE_RATE as f64;
    let duration = n as f64 / rate;
    let k = (END_HZ / START_HZ).ln();
    let fade = FADE_MS / 1000.0 * rate;
    (0..n)
        .map(|i| {
            let t = i as f64 / rate;
            // Varredura logarítmica: a fase é a integral da frequência.
            let phase = 2.0 * PI * START_HZ * duration / k * ((t / duration * k).exp() - 1.0);
            let edge = (i as f64).min((n - 1 - i) as f64);
            let envelope = if edge < fade { 0.5 - 0.5 * (PI * edge / fade).cos() } else { 1.0 };
            (AMPLITUDE * envelope * phase.sin()) as f32
        })
        .collect()
});

/// O sinal (mono, [`SAMPLE_RATE`] Hz).
pub fn signal() -> &'static [f32] {
    &SIGNAL
}

/// Onde o sinal aparece em `recording` (mono, [`SAMPLE_RATE`] Hz): o índice da amostra em que
/// ele começa, e a confiança (pico da correlação sobre o RMS dela; acima de ~8 é um achado
/// claro). `None` se a gravação for curta demais.
///
/// Com eco, o som direto chega primeiro mas nem sempre é o mais forte: vale o primeiro pico
/// com pelo menos metade do maior.
pub fn find(recording: &[f32], signal: &[f32]) -> Option<(usize, f32)> {
    if signal.is_empty() || recording.len() < signal.len() {
        return None;
    }
    let lags = recording.len() - signal.len() + 1;
    let corr: Vec<f32> = (0..lags)
        .map(|k| recording[k..k + signal.len()].iter().zip(signal).map(|(r, s)| r * s).sum::<f32>().abs())
        .collect();
    let max = corr.iter().copied().fold(0f32, f32::max);
    if max <= 0.0 {
        return None;
    }
    let rms = (corr.iter().map(|c| c * c).sum::<f32>() / corr.len() as f32).sqrt();
    // O primeiro ponto acima da metade do máximo, e daí o topo daquele pico.
    let first = corr.iter().position(|&c| c >= max * 0.5)?;
    let window = (SAMPLE_RATE / 1000) as usize; // 1 ms
    let end = (first + window).min(corr.len());
    let (offset, peak) = corr[first..end]
        .iter()
        .copied()
        .enumerate()
        .fold((0, 0f32), |best, (i, c)| if c > best.1 { (i, c) } else { best });
    Some((first + offset, peak / rms.max(f32::MIN_POSITIVE)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ruído determinístico em [-a, a].
    fn noise(n: usize, a: f32) -> Vec<f32> {
        let mut x = 0x1234_5678u32;
        (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x as f32 / u32::MAX as f32 * 2.0 - 1.0) * a
            })
            .collect()
    }

    #[test]
    fn finds_the_signal_in_noise_with_echo() {
        let s = signal();
        let mut rec = noise(24_000, 0.05);
        let at = 7_321;
        for (i, v) in s.iter().enumerate() {
            rec[at + i] += v * 0.2; // som direto, fraco
            rec[at + 900 + i] += v * 0.3; // eco mais forte, 19 ms depois
        }
        let (found, confidence) = find(&rec, s).unwrap();
        assert!(found.abs_diff(at) <= 2, "achou em {found}, esperado {at}");
        assert!(confidence > 8.0, "confiança {confidence}");
    }

    #[test]
    fn low_confidence_without_the_signal() {
        let rec = noise(24_000, 0.1);
        let (_, confidence) = find(&rec, signal()).unwrap();
        assert!(confidence < 8.0, "confiança {confidence}");
    }
}
