//! Suggestions are untrusted: validation rejects what can't apply and clamps the rest, and
//! applying keeps ids (and automation) stable where it can.

mod common;

use std::collections::BTreeMap;

use ai::{ChainOwner, Change, DeviceSpec, SendSpec, Suggestion, TrackRef, apply, validate};
use common::twelve_tracks;
use project::{AutomationPoint, Device, Lane, LaneTarget, TrackKind};

fn reverb_bus_and_send() -> Suggestion {
    Suggestion {
        changes: vec![
            Change::AddBus {
                key: "verb".into(),
                name: "Reverb".into(),
                color: "#5e5ce6".into(),
            },
            Change::SetInserts {
                owner: ChainOwner::Track {
                    track: TrackRef::New { new: "verb".into() },
                },
                devices: vec![DeviceSpec::new("reverb", &[("mix", 1.0), ("decay", 2.5)])],
            },
            Change::SetSends {
                track: TrackRef::Id(8),
                sends: vec![SendSpec {
                    target: TrackRef::New { new: "verb".into() },
                    gain: 0.25,
                    pre: false,
                }],
            },
            Change::SetTrackGain {
                track: TrackRef::Id(8),
                gain: 0.9,
            },
            Change::SetTrackPan {
                track: TrackRef::Id(5),
                pan: -0.3,
            },
        ],
        messages: vec![],
    }
}

#[test]
fn a_bus_with_a_send_is_created_with_fresh_ids() {
    let s = twelve_tracks(0.1, 0.5);
    let applied = apply(&s.project, &reverb_bus_and_send()).unwrap();
    let p = &applied.project;
    let bus = p.tracks.iter().find(|t| t.name == "Reverb").unwrap();
    assert_eq!(bus.kind, TrackKind::Bus);
    assert_eq!(bus.id, 1000, "ids come from nextId");
    assert_eq!(bus.inserts[0].kind, "reverb");
    let vocal = p.tracks.iter().find(|t| t.id == 8).unwrap();
    assert_eq!(vocal.sends[0].target, bus.id);
    assert_eq!(vocal.gain, 0.9);
    assert!(p.next_id > 1002);
    assert!(p.validate().is_empty());
}

#[test]
fn suggestions_survive_json_and_keep_both_track_reference_forms() {
    let json = serde_json::to_string(&reverb_bus_and_send()).unwrap();
    assert!(json.contains(r#""track":{"new":"verb"}"#), "{json}");
    assert!(json.contains(r#""track":8"#), "{json}");
    assert!(json.contains(r#""op":"addBus""#), "{json}");
    let back: Suggestion = serde_json::from_str(&json).unwrap();
    assert_eq!(back, reverb_bus_and_send());
}

#[test]
fn replacing_a_chain_keeps_ids_and_automation_of_devices_that_stay() {
    let mut s = twelve_tracks(0.1, 0.5);
    let t = &mut s.project.tracks[0];
    t.inserts = vec![
        Device {
            id: 50,
            kind: "eq".into(),
            bypass: false,
            params: BTreeMap::new(),
        },
        Device {
            id: 51,
            kind: "delay".into(),
            bypass: false,
            params: BTreeMap::new(),
        },
    ];
    let point = AutomationPoint {
        frame: 0,
        value: 1.0,
    };
    t.automation = vec![
        Lane {
            id: 60,
            target: LaneTarget::Param {
                device: 50,
                param: "b1Gain".into(),
            },
            points: vec![point],
            visible: true,
        },
        Lane {
            id: 61,
            target: LaneTarget::Param {
                device: 51,
                param: "mix".into(),
            },
            points: vec![point],
            visible: true,
        },
    ];
    let suggestion = Suggestion {
        changes: vec![Change::SetInserts {
            owner: ChainOwner::Track {
                track: TrackRef::Id(1),
            },
            devices: vec![
                DeviceSpec::new("compressor", &[]),
                DeviceSpec::new("eq", &[("b1Gain", 3.0)]),
            ],
        }],
        messages: vec![],
    };
    let p = apply(&s.project, &suggestion).unwrap().project;
    let t = &p.tracks[0];
    assert_eq!(t.inserts[1].id, 50, "the EQ keeps its id");
    assert_eq!(t.inserts[0].id, 1000);
    let lanes: Vec<u32> = t.automation.iter().map(|l| l.id).collect();
    assert_eq!(lanes, [60], "the delay's lane goes with the delay");
}

#[test]
fn out_of_range_values_are_clamped_and_unknown_parameters_dropped() {
    let s = twelve_tracks(0.1, 0.5);
    let suggestion = Suggestion {
        changes: vec![
            Change::SetTrackGain {
                track: TrackRef::Id(1),
                gain: 9.0,
            },
            Change::SetTrackPan {
                track: TrackRef::Id(1),
                pan: f32::NAN,
            },
            Change::SetInserts {
                owner: ChainOwner::Master,
                devices: vec![DeviceSpec::new(
                    "compressor",
                    &[("ratio", 100.0), ("sparkle", 1.0)],
                )],
            },
        ],
        messages: vec![],
    };
    let checked = validate(&s.project, &suggestion).unwrap();
    assert_eq!(checked.warnings.len(), 4, "{:#?}", checked.warnings);
    let Change::SetInserts { devices, .. } = &checked.suggestion.changes[2] else {
        panic!()
    };
    assert_eq!(devices[0].params.get("ratio"), Some(&20.0));
    assert!(!devices[0].params.contains_key("sparkle"));
    let p = apply(&s.project, &suggestion).unwrap().project;
    assert_eq!(p.tracks[0].gain, 4.0);
    assert_eq!(p.tracks[0].pan, 0.0);
}

#[test]
fn impossible_suggestions_are_rejected_whole() {
    let s = twelve_tracks(0.1, 0.5);
    let bad = |changes: Vec<Change>| {
        apply(
            &s.project,
            &Suggestion {
                changes,
                messages: vec![],
            },
        )
        .unwrap_err()
    };
    // Unknown track, bus used before it exists, unknown device.
    assert_eq!(
        bad(vec![Change::SetTrackGain {
            track: TrackRef::Id(77),
            gain: 1.0
        }])
        .len(),
        1
    );
    bad(vec![Change::SetTrackOutput {
        track: TrackRef::Id(1),
        output: Some(TrackRef::New { new: "x".into() }),
    }]);
    bad(vec![Change::SetInserts {
        owner: ChainOwner::Master,
        devices: vec![DeviceSpec::new("time-machine", &[])],
    }]);
    // Routing into an audio track.
    bad(vec![Change::SetTrackOutput {
        track: TrackRef::Id(1),
        output: Some(TrackRef::Id(2)),
    }]);
    // A loop: two buses routed into each other.
    let errors = bad(vec![
        Change::AddBus {
            key: "a".into(),
            name: "A".into(),
            color: String::new(),
        },
        Change::AddBus {
            key: "b".into(),
            name: "B".into(),
            color: String::new(),
        },
        Change::SetTrackOutput {
            track: TrackRef::New { new: "a".into() },
            output: Some(TrackRef::New { new: "b".into() }),
        },
        Change::SetTrackOutput {
            track: TrackRef::New { new: "b".into() },
            output: Some(TrackRef::New { new: "a".into() }),
        },
    ]);
    assert!(errors[0].contains("routing loop"), "{errors:?}");
    // Nothing was changed by a rejected suggestion.
    assert_eq!(s.project.tracks.len(), 12);
}
