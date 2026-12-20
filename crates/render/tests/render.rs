//! Offline project render: what it plays must match what the project describes, and a
//! section must match the same frames of a whole render.

use std::collections::BTreeMap;

use project::{
    AutomationPoint, Clip, Device, Lane, LaneTarget, LoopRegion, Project, SCHEMA_VERSION, Source,
    TimeSignature, Track, TrackKind, TrackSend, TuneEdits,
};
use render::{ProjectRender, RenderError, RenderOptions, Rendered};

const SR: u32 = 48_000;

fn noise(seed: u64, amp: f32, frames: usize) -> Vec<f32> {
    let mut x = seed;
    (0..frames)
        .map(|_| {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            amp * ((x >> 33) as u32 as f32 / (1u64 << 31) as f32 * 2.0 - 1.0)
        })
        .collect()
}

/// A sung-like tone: harmonics of `hz` with a soft attack and release.
fn tone(hz: f64, seconds: f64) -> Vec<f32> {
    let n = (seconds * f64::from(SR)) as usize;
    (0..n)
        .map(|i| {
            let t = i as f64 / f64::from(SR);
            let env = (t / 0.02).min(1.0) * ((seconds - t) / 0.02).clamp(0.0, 1.0);
            let s: f64 = (1..=6)
                .map(|h| (std::f64::consts::TAU * hz * h as f64 * t).sin() / h as f64)
                .sum();
            (0.3 * env * s) as f32
        })
        .collect()
}

fn max_diff_db(a: &[f32], b: &[f32]) -> f64 {
    assert_eq!(a.len(), b.len(), "length mismatch");
    let max = a
        .iter()
        .zip(b)
        .fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    20.0 * f64::from(max).log10()
}

fn track(id: u32, clips: Vec<Clip>) -> Track {
    Track {
        id,
        name: format!("Track {id}"),
        color: "#ff9f0a".into(),
        gain: 1.0,
        pan: 0.0,
        mute: false,
        solo: false,
        input_channel: 0,
        input_stereo: false,
        kind: TrackKind::Audio,
        output: None,
        sends: vec![],
        inserts: vec![],
        automation: vec![],
        clips,
    }
}

fn bus(id: u32) -> Track {
    Track {
        kind: TrackKind::Bus,
        ..track(id, vec![])
    }
}

fn clip(id: u32, source: u32, start: u64, offset: u64, length: u64) -> Clip {
    Clip {
        id,
        source_id: source,
        name: format!("clip {id}"),
        start,
        offset,
        length,
        gain: 1.0,
        fade_in: 0,
        fade_out: 0,
        tune: None,
    }
}

fn source(id: u32, frames: usize, channels: u32) -> Source {
    Source {
        id,
        name: format!("{id}.wav"),
        file: format!("audio/{id}.wav"),
        frames: frames as u64,
        channels,
        original_sample_rate: SR,
    }
}

fn project(tracks: Vec<Track>, sources: Vec<Source>) -> Project {
    Project {
        schema_version: SCHEMA_VERSION,
        id: "p".into(),
        name: "Test".into(),
        sample_rate: SR,
        tempo: 120.0,
        time_signature: TimeSignature {
            numerator: 4,
            denominator: 4,
        },
        master_gain: 1.0,
        metronome: true,
        loop_region: LoopRegion {
            enabled: true,
            start: 0,
            end: 1000,
        },
        tracks,
        master_inserts: vec![],
        sources,
        next_id: 1000,
        created_at: String::new(),
        modified_at: String::new(),
    }
}

fn device(id: u32, kind: &str, params: &[(&str, f32)]) -> Device {
    Device {
        id,
        kind: kind.into(),
        bypass: false,
        params: params
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// Renders with every source in `audio` added.
fn render(project: &Project, options: RenderOptions, audio: &[(u32, Vec<Vec<f32>>)]) -> Rendered {
    let mut r = ProjectRender::new(project.clone(), options);
    for (id, channels) in audio {
        r.add_source(*id, channels.clone()).unwrap();
    }
    r.render().unwrap()
}

fn range(range: std::ops::Range<u64>) -> RenderOptions {
    RenderOptions {
        range,
        solo: None,
        master_inserts: true,
    }
}

#[test]
fn untouched_project_nulls_against_its_source() {
    let frames = SR as usize;
    let (l, r) = (noise(1, 0.5, frames), noise(2, 0.5, frames));
    let p = project(
        vec![track(1, vec![clip(2, 3, 0, 0, frames as u64)])],
        vec![source(3, frames, 2)],
    );
    let out = render(
        &p,
        RenderOptions::whole(&p),
        &[(3, vec![l.clone(), r.clone()])],
    );
    assert_eq!(out.sample_rate, SR);
    assert!(max_diff_db(&out.left, &l) < -90.0);
    assert!(max_diff_db(&out.right, &r) < -90.0);
}

#[test]
fn a_section_matches_the_same_frames_of_a_whole_render() {
    let frames = 2 * SR as usize;
    let a = noise(3, 0.4, frames);
    let b = noise(4, 0.4, frames);
    let mut c1 = clip(10, 1, 1_000, 500, 60_000);
    c1.fade_in = 4_000;
    c1.fade_out = 9_000;
    let mut c2 = clip(11, 2, 20_000, 0, 50_000);
    c2.fade_in = 30_000;
    c2.fade_out = 2_000;
    c2.gain = 0.7;
    let p = project(
        vec![track(1, vec![c1]), track(2, vec![c2])],
        vec![source(1, frames, 1), source(2, frames, 1)],
    );
    let audio = [(1, vec![a]), (2, vec![b])];
    let whole = render(&p, range(0..80_000), &audio);
    // Starts: inside c1 after its fade-in (head cut), inside c2's fade-in (kept whole), inside
    // c1's fade-out, and past everything.
    for start in [10_000u64, 25_000, 55_000, 75_000] {
        let part = render(&p, range(start..80_000), &audio);
        let s = start as usize;
        assert!(
            max_diff_db(&part.left, &whole.left[s..]) < -120.0,
            "section from {start}"
        );
    }
}

#[test]
fn only_what_the_range_needs_is_loaded_and_kept() {
    let frames = 10 * SR as usize;
    let p = project(
        vec![
            track(1, vec![clip(10, 1, 0, 0, frames as u64)]),
            track(2, vec![clip(11, 2, frames as u64, 0, 1_000)]),
        ],
        vec![source(1, frames, 1), source(2, 1_000, 1)],
    );
    let mut r = ProjectRender::new(p, range(SR as u64..2 * SR as u64));
    let missing: Vec<u32> = r.missing_sources().iter().map(|s| s.id).collect();
    assert_eq!(missing, [1], "the second clip is outside the range");
    r.add_source(1, vec![noise(5, 0.5, frames)]).unwrap();
    assert_eq!(r.kept_frames(), u64::from(SR), "one second of ten is kept");
    assert!(r.missing_sources().is_empty());
    let out = r.render().unwrap();
    assert_eq!(out.left.len(), SR as usize);
}

#[test]
fn rendering_before_every_source_is_added_fails() {
    let p = project(
        vec![track(1, vec![clip(10, 1, 0, 0, 100)])],
        vec![source(1, 100, 1)],
    );
    let r = ProjectRender::new(p.clone(), RenderOptions::whole(&p));
    assert_eq!(
        r.render().unwrap_err(),
        RenderError::MissingSources(vec![1])
    );
    let mut r = ProjectRender::new(p.clone(), RenderOptions::whole(&p));
    assert_eq!(
        r.add_source(9, vec![vec![0.0]]).unwrap_err(),
        RenderError::UnknownSource(9)
    );
}

#[test]
fn mixer_routing_devices_and_solo_are_applied() {
    let frames = SR as usize / 10;
    let ones = vec![vec![0.5f32; frames]];
    let mut t1 = track(1, vec![clip(10, 1, 0, 0, frames as u64)]);
    t1.gain = 0.5;
    t1.output = Some(3);
    t1.sends = vec![TrackSend {
        id: 20,
        target: 4,
        gain: 1.0,
        pre: false,
    }];
    let mut t2 = track(2, vec![clip(11, 1, 0, 0, frames as u64)]);
    t2.mute = true;
    let mut b3 = bus(3);
    // Utility at −6.02 dB on the bus: 0.5 × 0.5 × 0.5.
    b3.inserts = vec![device(30, "utility", &[("gain", -6.0206)])];
    let b4 = bus(4);
    let mut p = project(vec![t1, t2, b3, b4], vec![source(1, frames, 1)]);
    p.master_inserts = vec![device(40, "utility", &[("gain", 6.0206)])];
    let at = frames - 1;

    let out = render(&p, RenderOptions::whole(&p), &[(1, ones.clone())]);
    // Bus 3 (0.125) plus the post-fader send to bus 4 (0.25), then +6 dB on the master.
    assert!((out.left[at] - 0.75).abs() < 1e-3, "{}", out.left[at]);

    let mut pre = RenderOptions::whole(&p);
    pre.master_inserts = false;
    let out = render(&p, pre, &[(1, ones.clone())]);
    assert!((out.left[at] - 0.375).abs() < 1e-3, "{}", out.left[at]);

    // Soloing the muted track: mute still wins, so silence.
    let mut solo = RenderOptions::whole(&p);
    solo.solo = Some(vec![2]);
    let out = render(&p, solo, &[(1, ones.clone())]);
    assert_eq!(out.left[at], 0.0);

    // An unknown device kind is skipped, not fatal.
    p.master_inserts.push(device(41, "from-the-future", &[]));
    let out = render(&p, RenderOptions::whole(&p), &[(1, ones)]);
    assert!((out.left[at] - 0.75).abs() < 1e-3);
}

#[test]
fn volume_automation_follows_its_lane() {
    let frames = SR as usize;
    let mut t = track(1, vec![clip(10, 1, 0, 0, frames as u64)]);
    t.automation = vec![Lane {
        id: 50,
        target: LaneTarget::Volume,
        points: vec![
            AutomationPoint {
                frame: 0,
                value: 0.0,
            },
            AutomationPoint {
                frame: frames as u64,
                value: 1.0,
            },
        ],
        visible: true,
    }];
    let p = project(vec![t], vec![source(1, frames, 1)]);
    let out = render(
        &p,
        RenderOptions::whole(&p),
        &[(1, vec![vec![0.5; frames]])],
    );
    let mid = frames / 2;
    assert!((out.left[mid] - 0.25).abs() < 1e-3, "{}", out.left[mid]);
    assert!(out.left[10] < 0.001);
}

#[test]
fn tuned_clips_play_unedited_notes_as_the_source_and_edits_only_where_they_are() {
    let audio: Vec<f32> = [220.0, 246.94, 261.63, 220.0]
        .iter()
        .flat_map(|&hz| tone(hz, 0.5))
        .collect();
    let frames = audio.len();
    let notes = tune::TuneSession::open(vec![audio.clone()], f64::from(SR))
        .describe()
        .notes;
    assert!(
        notes.len() >= 3,
        "the fixture should have notes: {}",
        notes.len()
    );

    let mut tuned = clip(10, 1, 0, 0, frames as u64);
    tuned.tune = Some(TuneEdits {
        notes: notes.clone(),
        key: None,
    });
    let plain = project(
        vec![track(1, vec![clip(10, 1, 0, 0, frames as u64)])],
        vec![source(1, frames, 1)],
    );
    let unedited = project(
        vec![track(1, vec![tuned.clone()])],
        vec![source(1, frames, 1)],
    );
    let src = [(1, vec![audio.clone()])];
    let a = render(&plain, RenderOptions::whole(&plain), &src);
    let b = render(&unedited, RenderOptions::whole(&unedited), &src);
    assert!(
        max_diff_db(&a.left, &b.left) < -120.0,
        "unedited notes null"
    );

    // Raise the second note a semitone: audio changes inside it, not in the first note.
    let mut edited = notes.clone();
    edited[1].shift = 1.0;
    let first_end = (notes[0].ne * f64::from(SR)) as usize - 2_400;
    tuned.tune = Some(TuneEdits {
        notes: edited.clone(),
        key: None,
    });
    let p = project(vec![track(1, vec![tuned])], vec![source(1, frames, 1)]);
    let c = render(&p, RenderOptions::whole(&p), &src);
    assert!(max_diff_db(&a.left[..first_end], &c.left[..first_end]) < -120.0);
    let (s, e) = (
        (edited[1].ns * f64::from(SR)) as usize + 2_400,
        (edited[1].ne * f64::from(SR)) as usize - 2_400,
    );
    assert!(
        max_diff_db(&a.left[s..e], &c.left[s..e]) > -40.0,
        "the edit is heard"
    );
}

#[test]
fn metronome_and_loop_are_off() {
    let frames = SR as usize;
    // An empty-ish project with the metronome and a short loop enabled: silence, full length.
    let p = project(
        vec![track(1, vec![clip(10, 1, 0, 0, frames as u64)])],
        vec![source(1, frames, 1)],
    );
    let out = render(
        &p,
        RenderOptions::whole(&p),
        &[(1, vec![vec![0.0; frames]])],
    );
    assert_eq!(out.left.len(), frames);
    assert!(out.left.iter().all(|&s| s == 0.0));
}
