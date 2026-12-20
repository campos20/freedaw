//! What the assistant proposes: a list of project changes made only of things FreeDAW already
//! has (mixer values, built-in devices, buses and sends). The UI previews a suggestion and
//! applies it as one undoable change; [`apply`] is the one implementation of what it does.
//!
//! Suggestions may come from the rule engine, templates or (on desktop) a local language
//! model, so [`validate`] never trusts them: unknown tracks, devices and parameters are
//! rejected or dropped, and every value is clamped to its range.

use std::collections::{BTreeMap, HashMap, HashSet};

use engine_core::MAX_INSERTS;
use project::{Device, LaneTarget, MAX_SENDS, Project, Track, TrackKind, TrackSend};
use serde::{Deserialize, Serialize};

use crate::device_kind;

/// Highest track or master fader gain (linear), as the engine clamps it.
pub const MAX_GAIN: f32 = 4.0;

/// A track already in the project (`id`), or one created by an earlier `addBus` change in
/// the same suggestion (`{ "new": key }`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TrackRef {
    Id(u32),
    New { new: String },
}

/// Whose insert chain a change replaces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ChainOwner {
    Master,
    Track { track: TrackRef },
}

/// A built-in device with its parameters (plain values by parameter id; missing ones keep
/// their default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DeviceSpec {
    pub kind: String,
    #[serde(default)]
    pub bypass: bool,
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(type = "Record<string, number>"))]
    pub params: BTreeMap<String, f32>,
}

impl DeviceSpec {
    pub fn new(kind: &str, params: &[(&str, f32)]) -> Self {
        Self {
            kind: kind.into(),
            bypass: false,
            params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SendSpec {
    pub target: TrackRef,
    /// Linear gain.
    pub gain: f32,
    #[serde(default)]
    pub pre: bool,
}

/// One change to the project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, rename = "SuggestionChange")
)]
pub enum Change {
    /// Master fader (linear gain).
    SetMasterGain {
        gain: f32,
    },
    /// Track fader (linear gain).
    SetTrackGain {
        track: TrackRef,
        gain: f32,
    },
    SetTrackPan {
        track: TrackRef,
        pan: f32,
    },
    /// Replaces an insert chain. Devices of a kind the chain already has keep their id (and
    /// their automation); automation of devices that go away is removed.
    SetInserts {
        owner: ChainOwner,
        devices: Vec<DeviceSpec>,
    },
    /// Creates a bus that later changes refer to as `{ "new": key }`.
    AddBus {
        key: String,
        name: String,
        color: String,
    },
    /// Routes a track into a bus, or to the master (`null`).
    SetTrackOutput {
        track: TrackRef,
        output: Option<TrackRef>,
    },
    /// Replaces a track's sends. Sends to a target it already sends to keep their id (and
    /// their automation).
    SetSends {
        track: TrackRef,
        sends: Vec<SendSpec>,
    },
}

/// A note for the user, translated by the UI as `ai.message.<code>` with `values`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, rename = "SuggestionMessage")
)]
pub struct Message {
    pub code: String,
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(type = "Record<string, number>"))]
    pub values: BTreeMap<String, f64>,
}

impl Message {
    pub fn new(code: &str, values: &[(&str, f64)]) -> Self {
        Self {
            code: code.into(),
            values: values.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Suggestion {
    pub changes: Vec<Change>,
    #[serde(default)]
    pub messages: Vec<Message>,
}

/// A suggestion that passed [`validate`]: every reference resolves and every value is in
/// range. `warnings` lists what was clamped or dropped on the way.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    pub suggestion: Suggestion,
    pub warnings: Vec<String>,
}

/// Checks a suggestion against `project`. Errors (unknown tracks or device kinds, a bus key
/// used before it is added, routing into something that isn't a bus, too many devices or
/// sends) reject it; out-of-range values are clamped and unknown parameters dropped, with a
/// warning each.
pub fn validate(project: &Project, suggestion: &Suggestion) -> Result<Checked, Vec<String>> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut buses: HashSet<String> = HashSet::new();
    let mut out = Suggestion {
        changes: Vec::with_capacity(suggestion.changes.len()),
        messages: suggestion.messages.clone(),
    };
    let track_ok = |r: &TrackRef, buses: &HashSet<String>, errors: &mut Vec<String>| match r {
        TrackRef::Id(id) => {
            let found = project.tracks.iter().any(|t| t.id == *id);
            if !found {
                errors.push(format!("unknown track {id}"));
            }
            found
        }
        TrackRef::New { new } => {
            let found = buses.contains(new);
            if !found {
                errors.push(format!("bus \"{new}\" is used before it is added"));
            }
            found
        }
    };
    let is_bus = |r: &TrackRef| match r {
        TrackRef::Id(id) => project
            .tracks
            .iter()
            .any(|t| t.id == *id && t.kind == TrackKind::Bus),
        TrackRef::New { .. } => true,
    };
    let gain = |what: &str, g: f32, warnings: &mut Vec<String>| {
        let v = if g.is_finite() {
            g.clamp(0.0, MAX_GAIN)
        } else {
            1.0
        };
        if v != g {
            warnings.push(format!("{what} gain {g} clamped to {v}"));
        }
        v
    };

    for (n, change) in suggestion.changes.iter().enumerate() {
        let at = |e: String| format!("change {}: {e}", n + 1);
        let mut errs = Vec::new();
        let mut warns = Vec::new();
        let checked = match change {
            Change::SetMasterGain { gain: g } => Change::SetMasterGain {
                gain: gain("master", *g, &mut warns),
            },
            Change::SetTrackGain { track, gain: g } => {
                track_ok(track, &buses, &mut errs);
                Change::SetTrackGain {
                    track: track.clone(),
                    gain: gain("track", *g, &mut warns),
                }
            }
            Change::SetTrackPan { track, pan } => {
                track_ok(track, &buses, &mut errs);
                let v = if pan.is_finite() {
                    pan.clamp(-1.0, 1.0)
                } else {
                    0.0
                };
                if v != *pan {
                    warns.push(format!("pan {pan} clamped to {v}"));
                }
                Change::SetTrackPan {
                    track: track.clone(),
                    pan: v,
                }
            }
            Change::SetInserts { owner, devices } => {
                if let ChainOwner::Track { track } = owner {
                    track_ok(track, &buses, &mut errs);
                }
                if devices.len() > MAX_INSERTS {
                    errs.push(format!(
                        "{} devices in one chain (at most {MAX_INSERTS})",
                        devices.len()
                    ));
                }
                Change::SetInserts {
                    owner: owner.clone(),
                    devices: devices
                        .iter()
                        .map(|d| check_device(d, &mut errs, &mut warns))
                        .collect(),
                }
            }
            Change::AddBus { key, name, color } => {
                if key.is_empty() || !buses.insert(key.clone()) {
                    errs.push(format!("bus key \"{key}\" is empty or used twice"));
                }
                Change::AddBus {
                    key: key.clone(),
                    name: if name.trim().is_empty() {
                        "Bus".into()
                    } else {
                        name.trim().to_string()
                    },
                    color: color.clone(),
                }
            }
            Change::SetTrackOutput { track, output } => {
                track_ok(track, &buses, &mut errs);
                if let Some(o) = output
                    && track_ok(o, &buses, &mut errs)
                {
                    if !is_bus(o) {
                        errs.push("tracks can only be routed into a bus".into());
                    }
                    if o == track {
                        errs.push("a track can't be routed into itself".into());
                    }
                }
                Change::SetTrackOutput {
                    track: track.clone(),
                    output: output.clone(),
                }
            }
            Change::SetSends { track, sends } => {
                track_ok(track, &buses, &mut errs);
                if sends.len() > MAX_SENDS {
                    errs.push(format!("{} sends (at most {MAX_SENDS})", sends.len()));
                }
                let mut seen = HashSet::new();
                for s in sends {
                    if track_ok(&s.target, &buses, &mut errs) && !is_bus(&s.target) {
                        errs.push("sends can only go to a bus".into());
                    }
                    if &s.target == track {
                        errs.push("a track can't send to itself".into());
                    }
                    if !seen.insert(&s.target) {
                        errs.push("two sends to the same bus".into());
                    }
                }
                Change::SetSends {
                    track: track.clone(),
                    sends: sends
                        .iter()
                        .map(|s| SendSpec {
                            target: s.target.clone(),
                            gain: gain("send", s.gain, &mut warns),
                            pre: s.pre,
                        })
                        .collect(),
                }
            }
        };
        errors.extend(errs.into_iter().map(at));
        warnings.extend(warns.into_iter().map(at));
        out.changes.push(checked);
    }
    if errors.is_empty() {
        Ok(Checked {
            suggestion: out,
            warnings,
        })
    } else {
        Err(errors)
    }
}

/// A device with unknown parameters dropped and values clamped; unknown kinds are errors.
fn check_device(
    d: &DeviceSpec,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> DeviceSpec {
    let Some(kind) = device_kind(&d.kind) else {
        errors.push(format!("unknown device \"{}\"", d.kind));
        return d.clone();
    };
    let mut params = BTreeMap::new();
    for (id, &value) in &d.params {
        match kind.params().iter().find(|p| p.id == id) {
            None => warnings.push(format!("{}: unknown parameter \"{id}\" dropped", d.kind)),
            Some(p) => {
                let v = p.clamp(value);
                if v != value {
                    warnings.push(format!("{}.{id} {value} clamped to {v}", d.kind));
                }
                params.insert(id.clone(), v);
            }
        }
    }
    DeviceSpec {
        kind: d.kind.clone(),
        bypass: d.bypass,
        params,
    }
}

/// The project after a suggestion, with the warnings from [`validate`].
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub project: Project,
    pub warnings: Vec<String>,
}

/// Validates `suggestion` and applies it to a copy of `project`. New objects take ids from
/// `next_id`. Rejected if it fails validation, creates a routing loop, or leaves the project
/// inconsistent.
pub fn apply(project: &Project, suggestion: &Suggestion) -> Result<Applied, Vec<String>> {
    let Checked {
        suggestion,
        warnings,
    } = validate(project, suggestion)?;
    let mut p = project.clone();
    let mut new_ids: HashMap<String, u32> = HashMap::new();
    let resolve = |r: &TrackRef, new_ids: &HashMap<String, u32>| match r {
        TrackRef::Id(id) => *id,
        TrackRef::New { new } => new_ids[new],
    };
    for change in &suggestion.changes {
        match change {
            Change::SetMasterGain { gain } => p.master_gain = *gain,
            Change::SetTrackGain { track, gain } => {
                track_mut(&mut p, resolve(track, &new_ids)).gain = *gain;
            }
            Change::SetTrackPan { track, pan } => {
                track_mut(&mut p, resolve(track, &new_ids)).pan = *pan;
            }
            Change::SetInserts { owner, devices } => {
                let mut next_id = p.next_id;
                let chain = match owner {
                    ChainOwner::Master => &mut p.master_inserts,
                    ChainOwner::Track { track } => {
                        &mut track_mut(&mut p, resolve(track, &new_ids)).inserts
                    }
                };
                let mut old: Vec<Device> = std::mem::take(chain);
                for spec in devices {
                    let id = match old.iter().position(|d| d.kind == spec.kind) {
                        Some(i) => old.remove(i).id,
                        None => {
                            next_id += 1;
                            next_id - 1
                        }
                    };
                    chain.push(Device {
                        id,
                        kind: spec.kind.clone(),
                        bypass: spec.bypass,
                        params: spec.params.clone(),
                    });
                }
                p.next_id = next_id;
                prune_lanes(&mut p);
            }
            Change::AddBus { key, name, color } => {
                let id = p.next_id;
                p.next_id += 1;
                new_ids.insert(key.clone(), id);
                p.tracks.push(new_bus(id, name, color));
            }
            Change::SetTrackOutput { track, output } => {
                let output = output.as_ref().map(|o| resolve(o, &new_ids));
                track_mut(&mut p, resolve(track, &new_ids)).output = output;
            }
            Change::SetSends { track, sends } => {
                let targets: Vec<(u32, f32, bool)> = sends
                    .iter()
                    .map(|s| (resolve(&s.target, &new_ids), s.gain, s.pre))
                    .collect();
                let mut next_id = p.next_id;
                let t = track_mut(&mut p, resolve(track, &new_ids));
                let mut old = std::mem::take(&mut t.sends);
                for (target, gain, pre) in targets {
                    let id = match old.iter().position(|s| s.target == target) {
                        Some(i) => old.remove(i).id,
                        None => {
                            next_id += 1;
                            next_id - 1
                        }
                    };
                    t.sends.push(TrackSend {
                        id,
                        target,
                        gain,
                        pre,
                    });
                }
                p.next_id = next_id;
                prune_lanes(&mut p);
            }
        }
    }
    if let Some(track) = routing_loop(&p) {
        return Err(vec![format!("routing loop through track {track}")]);
    }
    let issues = p.validate();
    if !issues.is_empty() {
        return Err(issues);
    }
    Ok(Applied {
        project: p,
        warnings,
    })
}

fn track_mut(p: &mut Project, id: u32) -> &mut Track {
    p.tracks
        .iter_mut()
        .find(|t| t.id == id)
        .expect("validated track reference")
}

fn new_bus(id: u32, name: &str, color: &str) -> Track {
    Track {
        id,
        name: name.into(),
        color: if color.is_empty() {
            "#8e8e93".into()
        } else {
            color.into()
        },
        gain: 1.0,
        pan: 0.0,
        mute: false,
        solo: false,
        input_channel: 0,
        input_stereo: false,
        kind: TrackKind::Bus,
        output: None,
        sends: vec![],
        inserts: vec![],
        automation: vec![],
        clips: vec![],
    }
}

/// Removes automation lanes whose send or device no longer exists on their track.
fn prune_lanes(p: &mut Project) {
    for t in &mut p.tracks {
        let (sends, inserts) = (&t.sends, &t.inserts);
        t.automation.retain(|lane| match &lane.target {
            LaneTarget::Volume | LaneTarget::Pan => true,
            LaneTarget::Send { send } => sends.iter().any(|s| s.id == *send),
            LaneTarget::Param { device, .. } => inserts.iter().any(|d| d.id == *device),
        });
    }
}

/// A track on a cycle of outputs and sends, if there is one.
fn routing_loop(p: &Project) -> Option<u32> {
    let edges: HashMap<u32, Vec<u32>> = p
        .tracks
        .iter()
        .map(|t| {
            let mut to: Vec<u32> = t.sends.iter().map(|s| s.target).collect();
            to.extend(t.output);
            (t.id, to)
        })
        .collect();
    // 0 = unvisited, 1 = on the current path, 2 = done.
    let mut state: HashMap<u32, u8> = HashMap::new();
    fn visit(id: u32, edges: &HashMap<u32, Vec<u32>>, state: &mut HashMap<u32, u8>) -> Option<u32> {
        match state.get(&id) {
            Some(1) => return Some(id),
            Some(2) => return None,
            _ => {}
        }
        state.insert(id, 1);
        for &next in edges.get(&id).into_iter().flatten() {
            if let Some(found) = visit(next, edges, state) {
                return Some(found);
            }
        }
        state.insert(id, 2);
        None
    }
    p.tracks
        .iter()
        .find_map(|t| visit(t.id, &edges, &mut state))
}
