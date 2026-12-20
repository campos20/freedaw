//! Style templates: data files that describe a target sound (master), a mix (per track role),
//! or a singing style (Tune). The rule engine compares a project with a template and proposes
//! a [`crate::Suggestion`] sized to that project, so a template holds targets and starting
//! points, not fixed settings.
//!
//! Templates are versioned like projects: every file carries `formatVersion`, and [`load`]
//! migrates older files forward before reading them. Bump [`FORMAT_VERSION`] and add a
//! migration to [`MIGRATIONS`] whenever the saved shape changes incompatibly; new optional
//! fields need neither.
//!
//! Built-in templates are named by genre and era only and their values are written by hand
//! from general engineering practice.

use std::collections::{BTreeMap, HashSet};

use engine_core::MAX_INSERTS;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::device_kind;
use crate::suggestion::DeviceSpec;

/// Current template file version.
pub const FORMAT_VERSION: u32 = 1;

/// A migration upgrades a template file from version `n` to `n + 1`, in place.
pub type Migration = fn(&mut Value) -> Result<(), String>;

/// `MIGRATIONS[i]` upgrades version `i + 1` to `i + 2`. Empty while only v1 exists.
pub const MIGRATIONS: &[Migration] = &[];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Template {
    pub format_version: u32,
    /// Stable id: `builtin.<name>` for built-ins, a random id for the user's own.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub master: Option<MasterTarget>,
    pub mix: Option<MixTarget>,
    pub tune: Option<TuneStyle>,
}

/// A point of a tonal-balance curve: level in dB relative to the 200 Hz–5 kHz average (as in
/// [`crate::Analysis::balance`]) at `hz`. Curves interpolate linearly on a log-frequency axis
/// and hold their end values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CurvePoint {
    pub hz: f32,
    pub db: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MasterTarget {
    /// Integrated loudness to reach, LUFS.
    pub integrated_lufs: f32,
    /// Highest true peak allowed, dBTP.
    pub true_peak_db: f32,
    /// Target tonal balance.
    pub tonal: Vec<CurvePoint>,
    /// How much of the gap to the tonal target the EQ closes, 0…1.
    pub eq_strength: f32,
    /// Largest boost or cut of any EQ band, dB.
    pub max_eq_db: f32,
    /// Bus compression, 0 (none) … 1 (heavy).
    pub compression: f32,
    /// Saturation, 0 (clean) … 1 (dense).
    pub color: f32,
    /// Low cut below this frequency, Hz.
    pub low_cut_hz: Option<f32>,
    /// Low end expected to be mono below this frequency, Hz (reported when it isn't).
    #[serde(default)]
    pub mono_below_hz: Option<f32>,
}

/// What a track does in the arrangement. Inferred when a template runs, never saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Role {
    LeadVocal,
    BackingVocal,
    Drums,
    Bass,
    Keys,
    Guitar,
    Synth,
    Fx,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MixTarget {
    /// Targets per role; roles not listed are left alone.
    pub roles: BTreeMap<Role, RoleTarget>,
    /// Buses to create (effect returns, groups), referred to by `key`.
    #[serde(default)]
    pub buses: Vec<BusSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RoleTarget {
    /// Loudness relative to the lead vocal (or the loudest role when there is none), LU.
    pub level_db: f32,
    pub pan: PanRule,
    /// Insert chain, starting values the rule engine adapts to the track.
    #[serde(default)]
    pub chain: Vec<DeviceSpec>,
    /// Send level to each bus by key, dB.
    #[serde(default)]
    pub sends: BTreeMap<String, f32>,
    /// Route the track into this bus (by key) instead of the master.
    #[serde(default)]
    pub output: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum PanRule {
    Center,
    /// Tracks of the role spread evenly across ±`width`.
    Spread {
        width: f32,
    },
    Fixed {
        pan: f32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BusSpec {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub chain: Vec<DeviceSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ScaleMode {
    /// The key Tune detects (or the clip's key when set).
    Detected,
    Chromatic,
}

/// A singing style for Tune.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TuneStyle {
    /// How far notes move to the scale, 0…1.
    pub correction: f32,
    /// How much slow pitch drift is flattened, 0…1.
    pub drift: f32,
    /// How much vibrato is removed, 0…1.
    pub vibrato: f32,
    pub scale: ScaleMode,
    pub quantize: Option<QuantizeStyle>,
    /// Notes shorter than this are left alone, ms.
    #[serde(default)]
    pub min_note_ms: f32,
    /// Reserved: note-to-note transition time, ms. Ignored until Tune supports it.
    #[serde(default)]
    pub transition_ms: Option<f32>,
    /// Reserved: vibrato to add. Ignored until Tune supports it.
    #[serde(default)]
    pub add_vibrato: Option<VibratoStyle>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QuantizeStyle {
    /// Grid lines per bar (4 = quarters, 16 = sixteenths).
    pub division: f32,
    /// 0…1 of the distance to the grid.
    pub strength: f32,
    /// Notes further than this from a grid line stay put, ms.
    pub tolerance_ms: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VibratoStyle {
    pub rate_hz: f32,
    pub depth_cents: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateError {
    /// Not JSON, or not shaped like a template after migration.
    Invalid(String),
    /// Written by a newer FreeDAW.
    TooNew { version: u32 },
    /// Well-formed but out of range or inconsistent (see [`Template::validate`]).
    Inconsistent(Vec<String>),
}

impl std::fmt::Display for TemplateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TemplateError::Invalid(e) => write!(f, "invalid template file: {e}"),
            TemplateError::TooNew { version } => write!(
                f,
                "this template was saved by a newer version of FreeDAW (format {version}, this version reads up to {FORMAT_VERSION})"
            ),
            TemplateError::Inconsistent(issues) => {
                write!(f, "the template is inconsistent: {}", issues.join("; "))
            }
        }
    }
}

impl std::error::Error for TemplateError {}

/// Reads a template file, migrating older versions, and validates it.
pub fn load(json: &str) -> Result<Template, TemplateError> {
    let mut doc: Value =
        serde_json::from_str(json).map_err(|e| TemplateError::Invalid(e.to_string()))?;
    let version =
        doc.get("formatVersion")
            .and_then(Value::as_u64)
            .ok_or_else(|| TemplateError::Invalid("missing formatVersion".into()))? as u32;
    if version == 0 {
        return Err(TemplateError::Invalid("formatVersion 0".into()));
    }
    if version > FORMAT_VERSION {
        return Err(TemplateError::TooNew { version });
    }
    for (i, migrate) in MIGRATIONS.iter().enumerate().skip(version as usize - 1) {
        migrate(&mut doc).map_err(TemplateError::Invalid)?;
        doc["formatVersion"] = Value::from(i as u32 + 2);
    }
    let template: Template =
        serde_json::from_value(doc).map_err(|e| TemplateError::Invalid(e.to_string()))?;
    let issues = template.validate();
    if issues.is_empty() {
        Ok(template)
    } else {
        Err(TemplateError::Inconsistent(issues))
    }
}

/// Writes a template file (current version, pretty-printed).
pub fn save(template: &Template) -> String {
    let mut t = template.clone();
    t.format_version = FORMAT_VERSION;
    serde_json::to_string_pretty(&t).expect("templates serialize")
}

impl Template {
    /// Problems that make the template unusable; empty when it is fine.
    pub fn validate(&self) -> Vec<String> {
        let mut issues = Vec::new();
        let mut range = |what: &str, v: f32, lo: f32, hi: f32| {
            if !(v.is_finite() && (lo..=hi).contains(&v)) {
                issues.push(format!("{what} {v} is outside {lo}…{hi}"));
            }
        };
        if let Some(m) = &self.master {
            range("master.integratedLufs", m.integrated_lufs, -30.0, -4.0);
            range("master.truePeakDb", m.true_peak_db, -6.0, 0.0);
            range("master.eqStrength", m.eq_strength, 0.0, 1.0);
            range("master.maxEqDb", m.max_eq_db, 0.0, 12.0);
            range("master.compression", m.compression, 0.0, 1.0);
            range("master.color", m.color, 0.0, 1.0);
            if let Some(hz) = m.low_cut_hz {
                range("master.lowCutHz", hz, 10.0, 200.0);
            }
            if let Some(hz) = m.mono_below_hz {
                range("master.monoBelowHz", hz, 20.0, 500.0);
            }
            for p in &m.tonal {
                range("master.tonal hz", p.hz, 20.0, 20_000.0);
                range("master.tonal db", p.db, -40.0, 24.0);
            }
        }
        if let Some(t) = &self.tune {
            range("tune.correction", t.correction, 0.0, 1.0);
            range("tune.drift", t.drift, 0.0, 1.0);
            range("tune.vibrato", t.vibrato, 0.0, 1.0);
            range("tune.minNoteMs", t.min_note_ms, 0.0, 2000.0);
            if let Some(q) = &t.quantize {
                range("tune.quantize.division", q.division, 1.0, 64.0);
                range("tune.quantize.strength", q.strength, 0.0, 1.0);
                range("tune.quantize.toleranceMs", q.tolerance_ms, 0.0, 1000.0);
            }
        }
        if let Some(mix) = &self.mix {
            let mut keys = HashSet::new();
            for bus in &mix.buses {
                if bus.key.is_empty() || !keys.insert(bus.key.as_str()) {
                    issues.push(format!("bus key \"{}\" is empty or used twice", bus.key));
                }
                check_chain(&format!("bus {}", bus.key), &bus.chain, &mut issues);
            }
            for (role, target) in &mix.roles {
                let what = format!("{role:?}");
                if !(target.level_db.is_finite() && (-60.0..=12.0).contains(&target.level_db)) {
                    issues.push(format!(
                        "{what}.levelDb {} is outside -60…12",
                        target.level_db
                    ));
                }
                match target.pan {
                    PanRule::Center => {}
                    PanRule::Spread { width: v } | PanRule::Fixed { pan: v } => {
                        if !(v.is_finite() && (-1.0..=1.0).contains(&v)) {
                            issues.push(format!("{what}.pan {v} is outside -1…1"));
                        }
                    }
                }
                check_chain(&what, &target.chain, &mut issues);
                for key in target.sends.keys().chain(&target.output) {
                    if !keys.contains(key.as_str()) {
                        issues.push(format!("{what} refers to unknown bus \"{key}\""));
                    }
                }
            }
        }
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            issues.push("a template needs an id and a name".into());
        }
        if self.master.is_none() && self.mix.is_none() && self.tune.is_none() {
            issues.push("a template needs a master, mix or tune section".into());
        }
        issues
    }
}

/// Device kinds and parameters must exist and values must be in range (templates are written
/// carefully; nothing is silently clamped here).
fn check_chain(what: &str, chain: &[DeviceSpec], issues: &mut Vec<String>) {
    if chain.len() > MAX_INSERTS {
        issues.push(format!("{what}: more than {MAX_INSERTS} devices"));
    }
    for d in chain {
        let Some(kind) = device_kind(&d.kind) else {
            issues.push(format!("{what}: unknown device \"{}\"", d.kind));
            continue;
        };
        for (id, &v) in &d.params {
            match kind.params().iter().find(|p| p.id == id) {
                None => issues.push(format!("{what}: {} has no parameter \"{id}\"", d.kind)),
                Some(p) if p.clamp(v) != v => {
                    issues.push(format!("{what}: {}.{id} {v} is out of range", d.kind));
                }
                Some(_) => {}
            }
        }
    }
}

/// `curve` sampled at `freqs` (log-frequency linear interpolation, ends held). An empty
/// curve is flat at 0 dB.
pub fn sample_curve(curve: &[CurvePoint], freqs: &[f32]) -> Vec<f32> {
    let mut pts: Vec<CurvePoint> = curve.to_vec();
    pts.sort_by(|a, b| a.hz.total_cmp(&b.hz));
    freqs
        .iter()
        .map(|&f| match pts.as_slice() {
            [] => 0.0,
            [only] => only.db,
            _ => {
                if f <= pts[0].hz {
                    return pts[0].db;
                }
                let last = pts[pts.len() - 1];
                if f >= last.hz {
                    return last.db;
                }
                let i = pts.iter().position(|p| p.hz >= f).unwrap_or(pts.len() - 1);
                let (a, b) = (pts[i - 1], pts[i]);
                let t = (f.log2() - a.hz.log2()) / (b.hz.log2() - a.hz.log2());
                a.db + t * (b.db - a.db)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn master_template() -> Template {
        Template {
            format_version: FORMAT_VERSION,
            id: "test.master".into(),
            name: "Test master".into(),
            description: String::new(),
            master: Some(MasterTarget {
                integrated_lufs: -14.0,
                true_peak_db: -1.0,
                tonal: vec![
                    CurvePoint { hz: 50.0, db: 6.0 },
                    CurvePoint {
                        hz: 1000.0,
                        db: 0.0,
                    },
                    CurvePoint {
                        hz: 10000.0,
                        db: -8.0,
                    },
                ],
                eq_strength: 0.6,
                max_eq_db: 4.0,
                compression: 0.3,
                color: 0.1,
                low_cut_hz: Some(30.0),
                mono_below_hz: Some(120.0),
            }),
            mix: None,
            tune: None,
        }
    }

    #[test]
    fn templates_round_trip_through_their_file_format() {
        let t = master_template();
        let json = save(&t);
        assert!(json.contains("\"formatVersion\": 1"));
        assert_eq!(load(&json).unwrap(), t);
    }

    #[test]
    fn newer_and_broken_files_are_rejected() {
        let mut v: Value = serde_json::from_str(&save(&master_template())).unwrap();
        v["formatVersion"] = Value::from(FORMAT_VERSION + 1);
        assert_eq!(
            load(&v.to_string()).unwrap_err(),
            TemplateError::TooNew {
                version: FORMAT_VERSION + 1
            }
        );
        assert!(matches!(load("{}"), Err(TemplateError::Invalid(_))));
        assert!(matches!(load("not json"), Err(TemplateError::Invalid(_))));
    }

    #[test]
    fn out_of_range_values_and_unknown_references_are_reported() {
        let mut t = master_template();
        t.master.as_mut().unwrap().integrated_lufs = -2.0;
        t.mix = Some(MixTarget {
            roles: BTreeMap::from([(
                Role::LeadVocal,
                RoleTarget {
                    level_db: 0.0,
                    pan: PanRule::Center,
                    chain: vec![
                        DeviceSpec::new("compressor", &[("ratio", 50.0)]),
                        DeviceSpec::new("flanger", &[]),
                        DeviceSpec::new("eq", &[("nope", 1.0)]),
                    ],
                    sends: BTreeMap::from([("verb".to_string(), -12.0)]),
                    output: None,
                },
            )]),
            buses: vec![],
        });
        let issues = t.validate();
        assert_eq!(issues.len(), 5, "{issues:#?}");
        let Err(TemplateError::Inconsistent(_)) = load(&save(&t)) else {
            panic!("should be rejected");
        };
    }

    #[test]
    fn curves_interpolate_on_a_log_axis() {
        let pts = master_template().master.unwrap().tonal;
        let s = sample_curve(&pts, &[20.0, 50.0, 1000.0, 3162.28, 20000.0]);
        assert_eq!(s[0], 6.0);
        assert_eq!(s[1], 6.0);
        assert_eq!(s[2], 0.0);
        assert!((s[3] + 4.0).abs() < 1e-3, "{}", s[3]);
        assert_eq!(s[4], -8.0);
        assert_eq!(sample_curve(&[], &[100.0]), [0.0]);
    }
}
