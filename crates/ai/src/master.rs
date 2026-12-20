//! Mastering by rules: compares the mix with a [`MasterTarget`] and builds a master insert
//! chain of built-in devices (EQ → Compressor → Saturation → [Utility] → Limiter) that
//! closes the gap.
//!
//! The chain is tried on the mix itself ([`crate::chain::process`] runs the engine's own DSP),
//! and the limiter's input gain and ceiling are adjusted until the loudness and true-peak
//! targets are met, so the result is measured, not guessed.

use engine_core::devices::{Coefs, FilterType};
use project::Project;

use crate::analysis::{self, Analysis, BANDS, FLOOR_DB, band_centers};
use crate::chain;
use crate::suggestion::{ChainOwner, Change, DeviceSpec, Message, Suggestion};
use crate::template::{MasterTarget, sample_curve};

/// Loudness tolerance the loop aims for (well inside the ±1 LU promise). The true peak must
/// end at or under the target; the ceiling drops by this margin more than it overshot.
const LUFS_TOLERANCE: f32 = 0.3;
const PEAK_MARGIN: f32 = 0.05;
const MAX_PASSES: usize = 12;

/// Fixed corner frequencies of the master EQ's shelves, Hz.
const LOW_SHELF_HZ: f32 = 100.0;
const HIGH_SHELF_HZ: f32 = 8000.0;
const SHELF_Q: f32 = 0.71;
const BELL_Q: f32 = 1.0;
/// Bells are placed between these frequencies, Hz.
const BELL_RANGE: std::ops::RangeInclusive<f32> = 150.0..=6000.0;
const MAX_BELLS: usize = 3;
/// Bands quieter than this (relative to the 200 Hz–5 kHz average) have nothing to EQ.
const EMPTY_BAND_DB: f32 = -60.0;

#[derive(Debug, Clone, PartialEq)]
pub struct MasterResult {
    pub suggestion: Suggestion,
    /// The mix as it is.
    pub before: Analysis,
    /// The mix through the suggested chain.
    pub after: Analysis,
}

/// The project as the master analysis should hear it: no master inserts and the master fader
/// at unity (the suggested chain then decides the output level; the suggestion resets the
/// fader to unity). Render this with every track as it plays.
pub fn prepare(project: &Project) -> Project {
    let mut p = project.clone();
    p.master_inserts.clear();
    p.master_gain = 1.0;
    p
}

/// Suggests a master chain for `left`/`right` (the mix rendered from [`prepare`]) at `rate`.
pub fn suggest(
    project: &Project,
    left: &[f32],
    right: &[f32],
    rate: f64,
    target: &MasterTarget,
) -> MasterResult {
    let before = analysis::analyze(left, right, rate);
    let mut messages = Vec::new();
    if before.integrated_lufs <= FLOOR_DB {
        messages.push(Message::new("masterSilent", &[]));
        return MasterResult {
            suggestion: Suggestion {
                changes: vec![],
                messages,
            },
            after: before.clone(),
            before,
        };
    }

    // Tonal balance, then dynamics and color on the EQ'd signal.
    let eq = eq_for(&before.balance, target, rate);
    let mut pre_chain = vec![eq];
    let (mut l, mut r) = (left.to_vec(), right.to_vec());
    chain::process(&pre_chain, &mut l, &mut r, rate, project.tempo);
    let eq_lufs = analysis::analyze_loudness(&l, &r, rate);
    let mut rest = Vec::new();
    if target.compression > 0.02 {
        let c = target.compression;
        rest.push(DeviceSpec::new(
            "compressor",
            &[
                ("threshold", (eq_lufs + 8.0 - 10.0 * c).clamp(-60.0, 0.0)),
                ("ratio", 1.5 + 2.5 * c),
                ("attack", 30.0 - 20.0 * c),
                ("release", 150.0),
                ("knee", 6.0),
                ("makeup", 0.0),
                ("mix", 1.0),
            ],
        ));
    }
    if target.color > 0.02 {
        let c = target.color;
        rest.push(DeviceSpec::new(
            "saturation",
            &[
                ("drive", 3.0 + 9.0 * c),
                ("tone", 20_000.0 - 10_000.0 * c),
                ("output", 0.0),
                ("mix", 0.2 + 0.5 * c),
            ],
        ));
    }
    chain::process(&rest, &mut l, &mut r, rate, project.tempo);
    pre_chain.extend(rest);

    // Loudness and peak: adjust input gain and ceiling until both targets hold.
    let mut gain_db = target.integrated_lufs - analysis::analyze_loudness(&l, &r, rate);
    let mut ceiling = (target.true_peak_db - 0.5).max(-24.0);
    // (miss, tail, left, right) of the best pass so far.
    type Pass = (f32, Vec<DeviceSpec>, Vec<f32>, Vec<f32>);
    let mut best: Option<Pass> = None;
    for _ in 0..MAX_PASSES {
        let tail = loudness_tail(gain_db, ceiling);
        let (mut ol, mut or) = (l.clone(), r.clone());
        chain::process(&tail, &mut ol, &mut or, rate, project.tempo);
        let lufs = analysis::analyze_loudness(&ol, &or, rate);
        let peak = analysis::true_peak_db(&ol).max(analysis::true_peak_db(&or));
        // Any pass that respects the peak target beats every pass that doesn't.
        let over = peak - target.true_peak_db;
        let miss =
            (target.integrated_lufs - lufs).abs() + if over > 0.0 { 1000.0 + over } else { 0.0 };
        if best.as_ref().is_none_or(|b| miss < b.0) {
            best = Some((miss, tail.clone(), ol, or));
        }
        if (target.integrated_lufs - lufs).abs() <= LUFS_TOLERANCE && peak <= target.true_peak_db {
            break;
        }
        gain_db = (gain_db + target.integrated_lufs - lufs).clamp(-36.0, 48.0);
        if peak > target.true_peak_db {
            ceiling = (ceiling - (peak - target.true_peak_db) - PEAK_MARGIN).max(-24.0);
        }
    }
    let (_, tail, ol, or) = best.expect("at least one pass");
    let after = analysis::analyze(&ol, &or, rate);

    let mut devices = pre_chain;
    devices.extend(tail);
    if (after.integrated_lufs - target.integrated_lufs).abs() > 1.0
        || after.true_peak_db > target.true_peak_db
    {
        messages.push(Message::new(
            "masterTargetMissed",
            &[
                ("lufs", f64::from(after.integrated_lufs)),
                ("target", f64::from(target.integrated_lufs)),
            ],
        ));
    }
    if let Some(hz) = target.mono_below_hz
        && before.low_correlation < 0.5
    {
        messages.push(Message::new(
            "masterWideLowEnd",
            &[
                ("hz", f64::from(hz)),
                ("correlation", f64::from(before.low_correlation)),
            ],
        ));
    }
    let mut changes = vec![Change::SetInserts {
        owner: ChainOwner::Master,
        devices,
    }];
    if project.master_gain != 1.0 {
        changes.push(Change::SetMasterGain { gain: 1.0 });
    }
    MasterResult {
        suggestion: Suggestion { changes, messages },
        before,
        after,
    }
}

/// Gain into the limiter: its own input gain up to 24 dB, the rest (or any cut) on a Utility
/// in front of it.
fn loudness_tail(gain_db: f32, ceiling: f32) -> Vec<DeviceSpec> {
    let limiter_gain = gain_db.clamp(0.0, 24.0);
    let rest = gain_db - limiter_gain;
    let mut tail = Vec::new();
    if rest.abs() > 0.01 {
        tail.push(DeviceSpec::new(
            "utility",
            &[("gain", rest.clamp(-60.0, 24.0))],
        ));
    }
    tail.push(DeviceSpec::new(
        "limiter",
        &[
            ("gain", limiter_gain),
            ("ceiling", ceiling),
            ("release", 60.0),
        ],
    ));
    tail
}

/// One EQ band as set on the device.
#[derive(Debug, Clone, Copy)]
struct Band {
    kind: FilterType,
    freq: f32,
    gain: f32,
    q: f32,
}

impl Band {
    fn response_db(&self, freq: f32, rate: f64) -> f32 {
        Coefs::design(
            self.kind,
            f64::from(self.freq),
            f64::from(self.q),
            f64::from(self.gain),
            rate,
        )
        .magnitude_db(f64::from(freq), rate) as f32
    }
}

/// The master EQ: a low cut, shelves for the ends of the spectrum and up to three bells
/// where the remaining gap to the tonal target is largest.
fn eq_for(balance: &[f32], target: &MasterTarget, rate: f64) -> DeviceSpec {
    let centers = band_centers();
    let want = sample_curve(&target.tonal, &centers);
    // The gap per band, smoothed over neighbours; empty bands and the extremes are left out.
    let raw: Vec<Option<f32>> = (0..BANDS)
        .map(|i| {
            let usable = balance[i] > EMPTY_BAND_DB && (30.0..=16_000.0).contains(&centers[i]);
            usable.then(|| want[i] - balance[i])
        })
        .collect();
    let gap: Vec<Option<f32>> = (0..BANDS)
        .map(|i| {
            raw[i]?;
            let near: Vec<f32> = (i.saturating_sub(1)..=(i + 1).min(BANDS - 1))
                .filter_map(|j| raw[j])
                .collect();
            Some(target.eq_strength * near.iter().sum::<f32>() / near.len() as f32)
        })
        .collect();
    let limit = |g: f32| g.clamp(-target.max_eq_db, target.max_eq_db);
    let mean_gap = |range: std::ops::RangeInclusive<f32>| {
        let v: Vec<f32> = (0..BANDS)
            .filter(|&i| range.contains(&centers[i]))
            .filter_map(|i| gap[i])
            .collect();
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<f32>() / v.len() as f32
        }
    };

    let mut bands = vec![
        Band {
            kind: FilterType::LowShelf,
            freq: LOW_SHELF_HZ,
            gain: limit(mean_gap(30.0..=100.0)),
            q: SHELF_Q,
        },
        Band {
            kind: FilterType::HighShelf,
            freq: HIGH_SHELF_HZ,
            gain: limit(mean_gap(8_000.0..=16_000.0)),
            q: SHELF_Q,
        },
    ];
    let mut bells = Vec::new();
    for _ in 0..MAX_BELLS {
        let residual = |i: usize, bands: &[Band]| -> Option<f32> {
            let have: f32 = bands.iter().map(|b| b.response_db(centers[i], rate)).sum();
            gap[i].map(|g| g - have)
        };
        let all: Vec<Band> = bands.iter().chain(&bells).copied().collect();
        let pick = (0..BANDS)
            .filter(|&i| BELL_RANGE.contains(&centers[i]))
            .filter_map(|i| residual(i, &all).map(|r| (i, r)))
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
        match pick {
            Some((i, r)) if r.abs() >= 0.75 => bells.push(Band {
                kind: FilterType::Bell,
                freq: centers[i].round(),
                gain: limit(r),
                q: BELL_Q,
            }),
            _ => break,
        }
    }
    bells.sort_by(|a, b| a.freq.total_cmp(&b.freq));

    // Device bands: 1 low cut, 2 low shelf, 3–5 bells, 7 high shelf (6 and 8 stay off).
    let mut params: Vec<(String, f32)> = Vec::new();
    let mut set = |band: usize, on: bool, kind: f32, freq: f32, gain: f32, q: f32| {
        params.push((format!("b{band}On"), if on { 1.0 } else { 0.0 }));
        params.push((format!("b{band}Type"), kind));
        params.push((format!("b{band}Freq"), freq));
        params.push((format!("b{band}Gain"), gain));
        params.push((format!("b{band}Q"), q));
    };
    let audible = |g: f32| g.abs() >= 0.25;
    let cut = target.low_cut_hz;
    set(1, cut.is_some(), 0.0, cut.unwrap_or(30.0), 0.0, SHELF_Q);
    let low = bands[0];
    set(2, audible(low.gain), 1.0, low.freq, round(low.gain), low.q);
    for slot in 0..MAX_BELLS {
        match bells.get(slot) {
            Some(b) => set(3 + slot, audible(b.gain), 2.0, b.freq, round(b.gain), b.q),
            None => set(3 + slot, false, 2.0, 1000.0, 0.0, BELL_Q),
        }
    }
    let high = bands.remove(1);
    set(
        7,
        audible(high.gain),
        3.0,
        high.freq,
        round(high.gain),
        high.q,
    );
    let mut spec = DeviceSpec::new("eq", &[]);
    spec.params = params.into_iter().collect();
    spec
}

/// EQ gains are shown to a tenth of a dB; suggest them that way.
fn round(db: f32) -> f32 {
    (db * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::CurvePoint;

    #[test]
    fn eq_closes_part_of_the_tonal_gap_within_its_limit() {
        // A mix 6 dB light in the lows and 6 dB heavy in the highs, against a flat target.
        let centers = band_centers();
        let balance: Vec<f32> = centers
            .iter()
            .map(|&f| {
                if f < 100.0 {
                    -6.0
                } else if f > 8000.0 {
                    6.0
                } else {
                    0.0
                }
            })
            .collect();
        let target = MasterTarget {
            integrated_lufs: -14.0,
            true_peak_db: -1.0,
            tonal: vec![CurvePoint {
                hz: 1000.0,
                db: 0.0,
            }],
            eq_strength: 0.5,
            max_eq_db: 2.5,
            compression: 0.0,
            color: 0.0,
            low_cut_hz: None,
            mono_below_hz: None,
        };
        let eq = eq_for(&balance, &target, 48_000.0);
        assert_eq!(eq.params["b1On"], 0.0);
        assert_eq!(eq.params["b2On"], 1.0);
        assert!(
            eq.params["b2Gain"] > 1.0 && eq.params["b2Gain"] <= 2.5,
            "{:?}",
            eq.params
        );
        assert!(eq.params["b7Gain"] < -1.0 && eq.params["b7Gain"] >= -2.5);
        // Every value is valid for the device.
        let kind = crate::device_kind("eq").unwrap();
        for (id, v) in &eq.params {
            let p = kind.params().iter().find(|p| p.id == id).unwrap();
            assert_eq!(p.clamp(*v), *v, "{id}");
        }
    }
}
