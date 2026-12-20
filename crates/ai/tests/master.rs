//! M9: a master template lands the 12-track session on its loudness target with the true
//! peak at or under its ceiling, and what the rule engine predicts is what the project plays.

mod common;

use ai::template::{CurvePoint, MasterTarget};
use ai::{Change, analyze, apply, master};
use common::{SR, render_project, twelve_tracks};

fn target(lufs: f32, peak: f32, compression: f32, color: f32) -> MasterTarget {
    MasterTarget {
        integrated_lufs: lufs,
        true_peak_db: peak,
        tonal: vec![
            CurvePoint { hz: 40.0, db: 4.0 },
            CurvePoint {
                hz: 1000.0,
                db: 0.0,
            },
            CurvePoint {
                hz: 12_000.0,
                db: -10.0,
            },
        ],
        eq_strength: 0.5,
        max_eq_db: 4.0,
        compression,
        color,
        low_cut_hz: Some(30.0),
        mono_below_hz: Some(120.0),
    }
}

/// Masters the session to `t`, applies the suggestion and renders the result.
fn master_and_check(level: f32, t: &MasterTarget) {
    let s = twelve_tracks(12.0, level);
    let mix = render_project(&master::prepare(&s.project), &s.audio);
    let result = master::suggest(&s.project, &mix.left, &mix.right, f64::from(SR), t);
    assert!(
        result
            .suggestion
            .messages
            .iter()
            .all(|m| m.code != "masterTargetMissed"),
        "{:?}",
        result.suggestion.messages
    );
    // The suggestion resets the master fader and replaces the master chain.
    assert!(
        result
            .suggestion
            .changes
            .iter()
            .any(|c| matches!(c, Change::SetMasterGain { gain } if *gain == 1.0))
    );
    let applied = apply(&s.project, &result.suggestion).expect("valid suggestion");
    assert!(applied.warnings.is_empty(), "{:?}", applied.warnings);
    let chain: Vec<&str> = applied
        .project
        .master_inserts
        .iter()
        .map(|d| d.kind.as_str())
        .collect();
    assert_eq!(chain.first(), Some(&"eq"));
    assert_eq!(chain.last(), Some(&"limiter"));
    // The old Utility's id is reused if a Utility is still in the chain.
    if let Some(u) = applied
        .project
        .master_inserts
        .iter()
        .find(|d| d.kind == "utility")
    {
        assert_eq!(u.id, 900);
    }

    let out = render_project(&applied.project, &s.audio);
    let a = analyze(&out.left, &out.right, f64::from(SR));
    assert!(
        (a.integrated_lufs - t.integrated_lufs).abs() <= 1.0,
        "loudness {} vs target {}",
        a.integrated_lufs,
        t.integrated_lufs
    );
    assert!(
        a.true_peak_db <= t.true_peak_db,
        "true peak {} over {}",
        a.true_peak_db,
        t.true_peak_db
    );
    // The prediction is what the project plays.
    assert!(
        (a.integrated_lufs - result.after.integrated_lufs).abs() < 0.05,
        "predicted {} rendered {}",
        result.after.integrated_lufs,
        a.integrated_lufs
    );
    assert!((a.true_peak_db - result.after.true_peak_db).abs() < 0.05);
}

#[test]
fn streaming_master_reaches_minus_14_lufs() {
    master_and_check(0.5, &target(-14.0, -1.0, 0.3, 0.1));
}

#[test]
fn loud_master_reaches_minus_8_lufs() {
    master_and_check(0.5, &target(-8.0, -1.0, 0.7, 0.4));
}

#[test]
fn a_very_quiet_mix_is_brought_up_past_the_limiters_range() {
    // About −45 LUFS: needs more than the limiter's 24 dB of input gain.
    master_and_check(0.01, &target(-16.0, -1.5, 0.0, 0.0));
}

#[test]
fn silence_suggests_nothing() {
    let s = twelve_tracks(1.0, 0.0);
    let mix = render_project(&master::prepare(&s.project), &s.audio);
    let r = master::suggest(
        &s.project,
        &mix.left,
        &mix.right,
        f64::from(SR),
        &target(-14.0, -1.0, 0.3, 0.1),
    );
    assert!(r.suggestion.changes.is_empty());
    assert_eq!(r.suggestion.messages[0].code, "masterSilent");
}
