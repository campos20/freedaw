//! Measurements of a stereo signal: loudness (ITU-R BS.1770 / EBU R 128), true peak,
//! tonal balance in 1/3-octave bands and stereo image. Offline and deterministic.

use engine_core::devices::{Biquad, Coefs, FilterType};
use serde::{Deserialize, Serialize};
use tune::math::Fft;

/// Reported instead of −∞ (silence), so analyses stay valid JSON.
pub const FLOOR_DB: f32 = -120.0;

/// Centers of the 31 ISO 1/3-octave bands, 20 Hz to 20 kHz (base-2: 1 kHz × 2^(k/3)).
pub fn band_centers() -> [f32; BANDS] {
    std::array::from_fn(|i| 1000.0 * 2f32.powf((i as f32 - 17.0) / 3.0))
}

/// Number of 1/3-octave bands.
pub const BANDS: usize = 31;

/// Bands averaged to normalize the tonal balance (200 Hz to 5 kHz).
const BALANCE_REF: std::ops::RangeInclusive<f32> = 190.0..=5100.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, rename = "AudioAnalysis")
)]
pub struct Analysis {
    /// Seconds analyzed.
    pub duration: f32,
    /// Integrated loudness, LUFS (gated, BS.1770-4).
    pub integrated_lufs: f32,
    /// Loudest 3 s window, LUFS.
    pub short_term_max_lufs: f32,
    /// Loudest 400 ms window, LUFS.
    pub momentary_max_lufs: f32,
    /// Loudness range, LU (EBU Tech 3342).
    pub loudness_range: f32,
    /// True peak (4× oversampled), dBTP.
    pub true_peak_db: f32,
    pub sample_peak_db: f32,
    /// RMS of both channels, dBFS.
    pub rms_db: f32,
    /// Peak-to-loudness ratio: true peak − integrated loudness, dB.
    pub plr_db: f32,
    /// Left/right correlation, −1…1 (1 = mono).
    pub correlation: f32,
    /// Side energy relative to mid energy, dB (very negative = narrow).
    pub side_to_mid_db: f32,
    /// Left/right correlation below 150 Hz.
    pub low_correlation: f32,
    /// Level of each 1/3-octave band ([`band_centers`]) relative to the 200 Hz–5 kHz average,
    /// dB. Silent bands read [`FLOOR_DB`].
    pub balance: Vec<f32>,
}

/// Analyzes a stereo signal at `rate`. Silence gives floor values, never NaN.
pub fn analyze(left: &[f32], right: &[f32], rate: f64) -> Analysis {
    let n = left.len().min(right.len());
    let (left, right) = (&left[..n], &right[..n]);
    let loudness = Loudness::measure(left, right, rate);
    let true_peak = true_peak_db(left).max(true_peak_db(right));
    let sample_peak = left
        .iter()
        .chain(right)
        .fold(0.0f32, |m, &x| m.max(x.abs()));
    let sum_sq: f64 = left
        .iter()
        .chain(right)
        .map(|&x| f64::from(x) * f64::from(x))
        .sum();
    let rms = if n == 0 {
        0.0
    } else {
        (sum_sq / (2 * n) as f64).sqrt()
    };
    let integrated = loudness.integrated;
    Analysis {
        duration: (n as f64 / rate) as f32,
        integrated_lufs: integrated,
        short_term_max_lufs: loudness.short_term_max,
        momentary_max_lufs: loudness.momentary_max,
        loudness_range: loudness.range,
        true_peak_db: true_peak,
        sample_peak_db: to_db(f64::from(sample_peak)),
        rms_db: to_db(rms),
        plr_db: if integrated > FLOOR_DB {
            true_peak - integrated
        } else {
            0.0
        },
        correlation: correlation(left, right),
        side_to_mid_db: side_to_mid_db(left, right),
        low_correlation: low_correlation(left, right, rate),
        balance: balance(left, right, rate),
    }
}

/// Integrated loudness alone, LUFS (cheaper than a full [`analyze`]).
pub fn analyze_loudness(left: &[f32], right: &[f32], rate: f64) -> f32 {
    let n = left.len().min(right.len());
    Loudness::measure(&left[..n], &right[..n], rate).integrated
}

fn to_db(amplitude: f64) -> f32 {
    if amplitude > 0.0 {
        ((20.0 * amplitude.log10()) as f32).max(FLOOR_DB)
    } else {
        FLOOR_DB
    }
}

fn power_to_lufs(power: f64) -> f32 {
    if power > 0.0 {
        ((-0.691 + 10.0 * power.log10()) as f32).max(FLOOR_DB)
    } else {
        FLOOR_DB
    }
}

/// The K-weighting filters of BS.1770 (pre-filter shelf, then the RLB high-pass), designed
/// for any sample rate; at 48 kHz they equal the coefficients printed in the standard.
fn k_weighting(rate: f64) -> [Coefs; 2] {
    use std::f64::consts::PI;
    let (f0, g, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
    let k = (PI * f0 / rate).tan();
    let vh = 10f64.powf(g / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Coefs {
        b0: (vh + vb * k / q + k * k) / a0,
        b1: 2.0 * (k * k - vh) / a0,
        b2: (vh - vb * k / q + k * k) / a0,
        a1: 2.0 * (k * k - 1.0) / a0,
        a2: (1.0 - k / q + k * k) / a0,
    };
    let (f0, q) = (38.13547087602444, 0.5003270373238773);
    let k = (PI * f0 / rate).tan();
    let d = 1.0 + k / q + k * k;
    let highpass = Coefs {
        b0: 1.0,
        b1: -2.0,
        b2: 1.0,
        a1: 2.0 * (k * k - 1.0) / d,
        a2: (1.0 - k / q + k * k) / d,
    };
    [shelf, highpass]
}

struct Loudness {
    integrated: f32,
    short_term_max: f32,
    momentary_max: f32,
    range: f32,
}

impl Loudness {
    fn measure(left: &[f32], right: &[f32], rate: f64) -> Loudness {
        // Mean square of the K-weighted signal (summed over channels) per 100 ms step.
        let step = (rate * 0.1).round() as usize;
        let mut steps = Vec::with_capacity(left.len() / step.max(1) + 1);
        let coefs = k_weighting(rate);
        let mut filters = [[Biquad::default(); 2]; 2];
        for ch in &mut filters {
            ch[0].coefs = coefs[0];
            ch[1].coefs = coefs[1];
        }
        let mut acc = 0.0f64;
        for (i, (&l, &r)) in left.iter().zip(right).enumerate() {
            for (f, x) in filters.iter_mut().zip([l, r]) {
                let a = f[0].process(x);
                let y = f64::from(f[1].process(a));
                acc += y * y;
            }
            if (i + 1) % step == 0 {
                steps.push(acc / step as f64);
                acc = 0.0;
            }
        }
        // Windows of `len` steps, advancing one step (75 % overlap for 400 ms blocks).
        let windows = |len: usize| -> Vec<f64> {
            if steps.len() < len {
                return Vec::new();
            }
            steps
                .windows(len)
                .map(|w| w.iter().sum::<f64>() / len as f64)
                .collect()
        };
        let momentary = windows(4);
        let short_term = windows(30);
        let max = |v: &[f64]| power_to_lufs(v.iter().copied().fold(0.0, f64::max));

        // Integrated: absolute gate at −70 LUFS, then a relative gate 10 LU below.
        let abs_gate = lufs_to_power(-70.0);
        let gated: Vec<f64> = momentary
            .iter()
            .copied()
            .filter(|&p| p > abs_gate)
            .collect();
        let integrated = if gated.is_empty() {
            FLOOR_DB
        } else {
            let rel = mean(&gated) * lufs_to_power(-10.0) / lufs_to_power(0.0);
            let kept: Vec<f64> = gated.into_iter().filter(|&p| p > rel).collect();
            power_to_lufs(mean(&kept))
        };

        // Range: short-term values gated at −70 LUFS and 20 LU below their mean, 10th to 95th
        // percentile.
        let st: Vec<f64> = short_term
            .iter()
            .copied()
            .filter(|&p| p > abs_gate)
            .collect();
        let range = if st.is_empty() {
            0.0
        } else {
            let rel = mean(&st) * lufs_to_power(-20.0) / lufs_to_power(0.0);
            let mut kept: Vec<f32> = st
                .into_iter()
                .filter(|&p| p > rel)
                .map(power_to_lufs)
                .collect();
            kept.sort_by(f32::total_cmp);
            let pick = |q: f64| kept[((kept.len() - 1) as f64 * q).round() as usize];
            if kept.is_empty() {
                0.0
            } else {
                pick(0.95) - pick(0.10)
            }
        };
        Loudness {
            integrated,
            short_term_max: if short_term.is_empty() {
                max(&momentary)
            } else {
                max(&short_term)
            },
            momentary_max: max(&momentary),
            range,
        }
    }
}

fn lufs_to_power(lufs: f64) -> f64 {
    10f64.powf((lufs + 0.691) / 10.0)
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// Oversampling factor and taps per phase of the true-peak interpolator.
const TP_FACTOR: usize = 4;
const TP_TAPS: usize = 16;

/// Polyphase coefficients of a Kaiser-windowed sinc interpolator, `[phase][tap]`.
fn true_peak_filter() -> [[f64; TP_TAPS]; TP_FACTOR] {
    let len = TP_FACTOR * TP_TAPS;
    let center = (len - 1) as f64 / 2.0;
    let beta = 8.0;
    let bessel_i0 = |x: f64| {
        let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
        while term > 1e-12 * sum {
            term *= (x / (2.0 * k)).powi(2);
            sum += term;
            k += 1.0;
        }
        sum
    };
    let mut h = [[0.0; TP_TAPS]; TP_FACTOR];
    for n in 0..len {
        let t = (n as f64 - center) / TP_FACTOR as f64;
        let sinc = if t == 0.0 {
            1.0
        } else {
            (std::f64::consts::PI * t).sin() / (std::f64::consts::PI * t)
        };
        let w = (1.0 - ((n as f64 - center) / center).powi(2))
            .max(0.0)
            .sqrt();
        h[n % TP_FACTOR][n / TP_FACTOR] = sinc * bessel_i0(beta * w) / bessel_i0(beta);
    }
    // Each phase passes DC at unity.
    for phase in &mut h {
        let sum: f64 = phase.iter().sum();
        for c in phase.iter_mut() {
            *c /= sum;
        }
    }
    h
}

/// True peak of one channel, dBTP.
pub fn true_peak_db(x: &[f32]) -> f32 {
    let h = true_peak_filter();
    let mut hist = [0.0f64; TP_TAPS];
    let mut pos = 0;
    let mut peak = 0.0f64;
    for &s in x.iter().chain(std::iter::repeat_n(&0.0, TP_TAPS)) {
        hist[pos] = f64::from(s);
        for phase in &h {
            let mut y = 0.0;
            for (j, c) in phase.iter().enumerate() {
                y += c * hist[(pos + TP_TAPS - j) % TP_TAPS];
            }
            peak = peak.max(y.abs());
        }
        pos = (pos + 1) % TP_TAPS;
    }
    let sample = x.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
    to_db(peak.max(f64::from(sample)))
}

fn correlation(left: &[f32], right: &[f32]) -> f32 {
    let (mut lr, mut ll, mut rr) = (0.0f64, 0.0f64, 0.0f64);
    for (&l, &r) in left.iter().zip(right) {
        let (l, r) = (f64::from(l), f64::from(r));
        lr += l * r;
        ll += l * l;
        rr += r * r;
    }
    if ll == 0.0 || rr == 0.0 {
        // One silent side: no correlation; both silent: call it mono.
        return if ll == rr { 1.0 } else { 0.0 };
    }
    (lr / (ll * rr).sqrt()) as f32
}

fn side_to_mid_db(left: &[f32], right: &[f32]) -> f32 {
    let (mut mid, mut side) = (0.0f64, 0.0f64);
    for (&l, &r) in left.iter().zip(right) {
        let (m, s) = (f64::from(l + r) * 0.5, f64::from(l - r) * 0.5);
        mid += m * m;
        side += s * s;
    }
    if side == 0.0 {
        FLOOR_DB
    } else if mid == 0.0 {
        -FLOOR_DB
    } else {
        ((10.0 * (side / mid).log10()) as f32).clamp(FLOOR_DB, -FLOOR_DB)
    }
}

fn low_correlation(left: &[f32], right: &[f32], rate: f64) -> f32 {
    let lowpass = |x: &[f32]| -> Vec<f32> {
        let mut f = [Biquad::default(); 2];
        for b in &mut f {
            b.coefs = Coefs::design(FilterType::LowPass, 150.0, 0.707, 0.0, rate);
        }
        x.iter()
            .map(|&s| {
                let a = f[0].process(s);
                f[1].process(a)
            })
            .collect()
    };
    correlation(&lowpass(left), &lowpass(right))
}

/// FFT size and hop of the tonal-balance measurement.
const FFT_SIZE: usize = 4096;
const FFT_HOP: usize = 2048;

/// Tonal balance of the mid signal: energy per 1/3-octave band relative to the 200 Hz–5 kHz
/// average, over frames louder than −70 dBFS.
pub fn balance(left: &[f32], right: &[f32], rate: f64) -> Vec<f32> {
    let bins = band_power(left, right, rate);
    let centers = band_centers();
    let db: Vec<f32> = bins
        .iter()
        .map(|&p| {
            if p > 0.0 {
                (10.0 * p.log10()) as f32
            } else {
                f32::NAN
            }
        })
        .collect();
    let reference: Vec<f32> = centers
        .iter()
        .zip(&db)
        .filter(|(c, d)| BALANCE_REF.contains(c) && d.is_finite())
        .map(|(_, &d)| d)
        .collect();
    if reference.is_empty() {
        return vec![FLOOR_DB; BANDS];
    }
    let reference = reference.iter().sum::<f32>() / reference.len() as f32;
    db.iter()
        .map(|&d| {
            if d.is_finite() {
                (d - reference).max(FLOOR_DB)
            } else {
                FLOOR_DB
            }
        })
        .collect()
}

/// Mean power of the mid signal in each 1/3-octave band (linear, arbitrary scale).
fn band_power(left: &[f32], right: &[f32], rate: f64) -> [f64; BANDS] {
    let fft = Fft::new(FFT_SIZE);
    let window: Vec<f64> = (0..FFT_SIZE)
        .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / FFT_SIZE as f64).cos())
        .collect();
    let mut spectrum = vec![0.0f64; FFT_SIZE / 2 + 1];
    let mut frames = 0usize;
    let (mut re, mut im) = (vec![0.0; FFT_SIZE], vec![0.0; FFT_SIZE]);
    let gate = 1e-7; // −70 dBFS mean square
    let mut start = 0;
    while start + FFT_SIZE <= left.len() {
        let mut energy = 0.0;
        for i in 0..FFT_SIZE {
            let m = f64::from(left[start + i] + right[start + i]) * 0.5;
            energy += m * m;
            re[i] = m * window[i];
            im[i] = 0.0;
        }
        start += FFT_HOP;
        if energy / (FFT_SIZE as f64) < gate {
            continue;
        }
        fft.forward(&mut re, &mut im);
        for (k, s) in spectrum.iter_mut().enumerate() {
            *s += re[k] * re[k] + im[k] * im[k];
        }
        frames += 1;
    }
    let mut out = [0.0f64; BANDS];
    if frames == 0 {
        return out;
    }
    let df = rate / FFT_SIZE as f64;
    let edge = 2f64.powf(1.0 / 6.0);
    for (band, &c) in out.iter_mut().zip(&band_centers()) {
        let (lo, hi) = (f64::from(c) / edge, f64::from(c) * edge);
        if lo >= rate / 2.0 {
            continue;
        }
        // Each bin covers [k − ½, k + ½]·df; count the part that falls inside the band.
        let first = ((lo / df) - 0.5).floor().max(1.0) as usize;
        let last = (((hi / df) + 0.5).ceil() as usize).min(spectrum.len() - 1);
        let mut p = 0.0;
        for (k, s) in spectrum.iter().enumerate().take(last + 1).skip(first) {
            let (a, b) = ((k as f64 - 0.5) * df, (k as f64 + 0.5) * df);
            let overlap = (b.min(hi) - a.max(lo)).max(0.0) / df;
            p += s * overlap;
        }
        *band = p / frames as f64;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 48_000.0;

    fn sine(freq: f64, db: f64, seconds: f64, phase: f64) -> Vec<f32> {
        let amp = 10f64.powf(db / 20.0);
        (0..(seconds * SR) as usize)
            .map(|i| (amp * (std::f64::consts::TAU * freq * i as f64 / SR + phase).sin()) as f32)
            .collect()
    }

    #[test]
    fn k_weighting_matches_the_standard_at_48k() {
        // BS.1770-4, table 1 and 2.
        let [shelf, hp] = k_weighting(SR);
        for (got, want) in [
            (shelf.b0, 1.53512485958697),
            (shelf.b1, -2.69169618940638),
            (shelf.b2, 1.19839281085285),
            (shelf.a1, -1.69065929318241),
            (shelf.a2, 0.73248077421585),
            (hp.a1, -1.99004745483398),
            (hp.a2, 0.99007225036621),
        ] {
            assert!((got - want).abs() < 1e-8, "{got} vs {want}");
        }
    }

    #[test]
    fn a_stereo_1k_sine_at_minus_23_dbfs_reads_minus_23_lufs() {
        // EBU Tech 3341, test 1 and 2.
        for db in [-23.0, -33.0] {
            let s = sine(1000.0, db, 20.0, 0.0);
            let a = analyze(&s, &s, SR);
            assert!(
                (a.integrated_lufs - db as f32).abs() < 0.1,
                "{}",
                a.integrated_lufs
            );
            assert!((a.momentary_max_lufs - db as f32).abs() < 0.1);
            assert!((a.short_term_max_lufs - db as f32).abs() < 0.1);
            assert!(a.loudness_range < 0.1);
            assert!((a.correlation - 1.0).abs() < 1e-6);
            assert_eq!(a.side_to_mid_db, FLOOR_DB);
        }
    }

    #[test]
    fn gating_ignores_silence_and_quiet_passages() {
        // EBU Tech 3341, test 3 and 4 (shortened): −36, −23, −36 dBFS stereo sines → −23 LUFS;
        // with −72 dBFS stretches (under the absolute gate) around them → still −23 LUFS.
        let mut s = sine(1000.0, -36.0, 10.0, 0.0);
        s.extend(sine(1000.0, -23.0, 60.0, 0.0));
        s.extend(sine(1000.0, -36.0, 10.0, 0.0));
        let a = analyze(&s, &s, SR);
        assert!(
            (a.integrated_lufs + 23.0).abs() < 0.1,
            "{}",
            a.integrated_lufs
        );
        let mut t = sine(1000.0, -72.0, 10.0, 0.0);
        t.extend(sine(1000.0, -23.0, 20.0, 0.0));
        t.extend(sine(1000.0, -72.0, 10.0, 0.0));
        let a = analyze(&t, &t, SR);
        assert!(
            (a.integrated_lufs + 23.0).abs() < 0.1,
            "{}",
            a.integrated_lufs
        );
    }

    #[test]
    fn loudness_range_of_two_levels() {
        // EBU Tech 3342, test 1: 20 s at −20 dBFS then 20 s at −30 dBFS → LRA 10 LU (±1).
        let mut s = sine(1000.0, -20.0, 20.0, 0.0);
        s.extend(sine(1000.0, -30.0, 20.0, 0.0));
        let a = analyze(&s, &s, SR);
        assert!(
            (a.loudness_range - 10.0).abs() < 1.0,
            "{}",
            a.loudness_range
        );
    }

    #[test]
    fn true_peak_finds_the_peak_between_samples() {
        // A quarter-rate sine at 45°: every sample is 3 dB below the real peak.
        let s = sine(SR / 4.0, -6.0, 1.0, std::f64::consts::FRAC_PI_4);
        let a = analyze(&s, &s, SR);
        assert!(
            (a.sample_peak_db + 9.01).abs() < 0.05,
            "{}",
            a.sample_peak_db
        );
        assert!((a.true_peak_db + 6.0).abs() < 0.2, "{}", a.true_peak_db);
        // A low tone: true peak equals the sample peak.
        let s = sine(997.0, -1.0, 1.0, 0.3);
        assert!((true_peak_db(&s) + 1.0).abs() < 0.05);
    }

    #[test]
    fn balance_shows_where_the_energy_is() {
        let centers = band_centers();
        assert!((centers[17] - 1000.0).abs() < 1e-3);
        assert!((centers[0] - 19.69).abs() < 0.01);
        // A 100 Hz tone over quieter 1 kHz: the 100 Hz band stands out.
        let lo = sine(100.0, -10.0, 3.0, 0.0);
        let hi = sine(1000.0, -30.0, 3.0, 0.0);
        let s: Vec<f32> = lo.iter().zip(&hi).map(|(a, b)| a + b).collect();
        let a = analyze(&s, &s, SR);
        let b100 = a.balance[7];
        let b1k = a.balance[17];
        assert!((b100 - b1k - 20.0).abs() < 1.0, "{b100} {b1k}");
        let b6k = a.balance[25];
        assert!(b6k - b1k < -60.0, "nothing at 6.3 kHz: {b6k} vs {b1k}");
    }

    #[test]
    fn stereo_image_measures() {
        let l = sine(200.0, -10.0, 2.0, 0.0);
        let r: Vec<f32> = l.iter().map(|x| -x).collect();
        let a = analyze(&l, &r, SR);
        assert!((a.correlation + 1.0).abs() < 1e-4);
        assert!((a.low_correlation + 1.0).abs() < 1e-3);
        assert!(a.side_to_mid_db > 100.0);
    }

    #[test]
    fn silence_is_valid() {
        let s = vec![0.0f32; 48_000];
        let a = analyze(&s, &s, SR);
        assert_eq!(a.integrated_lufs, FLOOR_DB);
        assert_eq!(a.true_peak_db, FLOOR_DB);
        assert!(a.balance.iter().all(|&b| b == FLOOR_DB));
        assert!(serde_json::to_string(&a).is_ok());
    }
}
