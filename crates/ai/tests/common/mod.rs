//! A synthetic 12-track session (drums, bass, keys, pads, vocals, effects) for end-to-end
//! tests: built from deterministic signals, rendered with `render`.
#![allow(dead_code)]

use std::collections::BTreeMap;

use project::{
    Clip, Device, LoopRegion, Project, SCHEMA_VERSION, Source, TimeSignature, Track, TrackKind,
};
use render::{ProjectRender, RenderOptions, Rendered};

pub const SR: u32 = 48_000;

pub struct Session {
    pub project: Project,
    /// Decoded audio of every source, by id.
    pub audio: Vec<(u32, Vec<Vec<f32>>)>,
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32 as f32 / (1u64 << 31) as f32 * 2.0 - 1.0
    }
}

fn tau(f: f64, i: usize) -> f64 {
    std::f64::consts::TAU * f * i as f64 / f64::from(SR)
}

/// One source signal per track, `seconds` long at 120 bpm.
fn signal(kind: usize, seconds: f64, seed: u64) -> Vec<f32> {
    let n = (seconds * f64::from(SR)) as usize;
    let beat = SR as usize / 2;
    let mut rng = Lcg(seed);
    (0..n)
        .map(|i| {
            let t_beat = i % beat;
            let env = |decay: f64| (-(t_beat as f64) / (decay * f64::from(SR))).exp();
            let x = match kind {
                // Kick: falling sine on every beat.
                0 => env(0.12) * (tau(50.0 + 80.0 * env(0.03), t_beat)).sin(),
                // Snare: noise burst on beats 2 and 4.
                1 => {
                    if (i / beat) % 2 == 1 {
                        env(0.08) * f64::from(rng.next()) * 0.8
                    } else {
                        0.0
                    }
                }
                // Hats: short noise on every eighth.
                2 => {
                    let t8 = i % (beat / 2);
                    (-(t8 as f64) / (0.02 * f64::from(SR))).exp() * f64::from(rng.next()) * 0.3
                }
                // Bass: root notes, a bar each.
                3 => {
                    let f = [55.0, 43.65, 49.0, 41.2][(i / (4 * beat)) % 4];
                    0.6 * (tau(f, i).sin() + 0.3 * tau(2.0 * f, i).sin())
                }
                // Keys and pads: chords of harmonic tones.
                4..=6 => {
                    let root = [220.0, 174.6, 196.0, 164.8][(i / (4 * beat)) % 4];
                    let f = root * [1.0, 1.26, 1.5][kind - 4];
                    (1..=5)
                        .map(|h| tau(f * h as f64, i).sin() / (h * h) as f64)
                        .sum::<f64>()
                        * 0.25
                }
                // Vocals: a melody of harmonic tones with vibrato.
                7..=9 => {
                    let f = [440.0, 392.0, 349.2, 392.0, 440.0, 523.3, 493.9, 440.0]
                        [(i / beat) % 8]
                        * if kind == 7 { 1.0 } else { 0.75 };
                    let vib = 1.0 + 0.004 * tau(5.5, i).sin();
                    (1..=8)
                        .map(|h| tau(f * vib * h as f64, i).sin() / h as f64)
                        .sum::<f64>()
                        * 0.2
                }
                // Effects: filtered noise swell.
                _ => f64::from(rng.next()) * 0.1 * (tau(0.25, i).sin().abs()),
            };
            x as f32
        })
        .collect()
}

fn track(id: u32, name: &str, gain: f32, pan: f32, clip: Clip) -> Track {
    Track {
        id,
        name: name.into(),
        color: "#ff9f0a".into(),
        gain,
        pan,
        mute: false,
        solo: false,
        input_channel: 0,
        input_stereo: false,
        kind: TrackKind::Audio,
        output: None,
        sends: vec![],
        inserts: vec![],
        automation: vec![],
        clips: vec![clip],
    }
}

/// A 12-track session `seconds` long, mixed at `level` (linear gain on every fader).
pub fn twelve_tracks(seconds: f64, level: f32) -> Session {
    let names = [
        "Kick",
        "Snare",
        "Hats",
        "Bass",
        "Keys",
        "Pad A",
        "Pad B",
        "Lead vocal",
        "Backing 1",
        "Backing 2",
        "FX",
        "Room",
    ];
    let pans = [
        0.0, 0.0, 0.3, 0.0, -0.4, -0.7, 0.7, 0.0, -0.5, 0.5, 0.2, -0.2,
    ];
    let frames = (seconds * f64::from(SR)) as u64;
    let mut tracks = Vec::new();
    let mut sources = Vec::new();
    let mut audio = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let id = i as u32 + 1;
        let source = 100 + id;
        let sig = signal(i.min(10), seconds, 7 + i as u64);
        tracks.push(track(
            id,
            name,
            level,
            pans[i],
            Clip {
                id: 200 + id,
                source_id: source,
                name: (*name).into(),
                start: 0,
                offset: 0,
                length: frames,
                gain: 1.0,
                fade_in: 0,
                fade_out: 480,
                tune: None,
            },
        ));
        sources.push(Source {
            id: source,
            name: format!("{name}.wav"),
            file: format!("audio/{source}.wav"),
            frames,
            channels: 1,
            original_sample_rate: SR,
        });
        audio.push((source, vec![sig]));
    }
    let project = Project {
        schema_version: SCHEMA_VERSION,
        id: "session".into(),
        name: "Twelve tracks".into(),
        sample_rate: SR,
        tempo: 120.0,
        time_signature: TimeSignature {
            numerator: 4,
            denominator: 4,
        },
        master_gain: 0.8,
        metronome: false,
        loop_region: LoopRegion {
            enabled: false,
            start: 0,
            end: 0,
        },
        tracks,
        master_inserts: vec![Device {
            id: 900,
            kind: "utility".into(),
            bypass: false,
            params: BTreeMap::from([("gain".to_string(), -3.0)]),
        }],
        sources,
        next_id: 1000,
        created_at: String::new(),
        modified_at: String::new(),
    };
    Session { project, audio }
}

pub fn render_project(project: &Project, audio: &[(u32, Vec<Vec<f32>>)]) -> Rendered {
    let mut r = ProjectRender::new(project.clone(), RenderOptions::whole(project));
    for (id, channels) in audio {
        r.add_source(*id, channels.clone()).unwrap();
    }
    r.render().unwrap()
}
