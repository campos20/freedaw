//! Offline rendering of a whole project, faster than real time.
//!
//! [`ProjectRender`] turns a [`Project`] into the engine commands the UI's `EngineSync` would
//! send (tracks, routing, sends, insert devices, automation, clips, Tune segments), feeds them
//! to a private [`Engine`] at the project rate and renders a range of the timeline. It is the
//! one implementation both editions use: natively on desktop, in `worker-wasm` on the web.
//!
//! Sources are pushed in one at a time, already decoded at the project rate
//! ([`ProjectRender::add_source`]). Only the part of each source the range needs is kept,
//! so rendering a section of a long session doesn't hold every file in memory. The metronome
//! and the loop are always off.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use engine_core::automation::{AutomationTarget, Envelope};
use engine_core::devices::DeviceKind;
use engine_core::{
    AudioBuffer, Command, Engine, EngineController, MASTER_TRACK, MAX_CLIPS, MAX_SENDS, MAX_SOURCES,
};
use project::{Clip, LaneTarget, Project, Source, Track};
use tune::{CROSSFADE, PlannedSegment, TuneSession};

/// Frames handed to the engine per `process` call (it splits them into its own blocks).
const CHUNK_FRAMES: usize = 4096;

/// What to render.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Timeline range in project frames.
    pub range: Range<u64>,
    /// Plays only these tracks, as if they alone were soloed; `None` honors the project's
    /// solo buttons.
    pub solo: Option<Vec<u32>>,
    /// Include the master insert chain (false renders the mix before mastering).
    pub master_inserts: bool,
}

impl RenderOptions {
    /// The whole project as it plays: from 0 to the end of the last clip.
    pub fn whole(project: &Project) -> Self {
        Self {
            range: 0..project_end(project),
            solo: None,
            master_inserts: true,
        }
    }
}

/// Stereo audio at `sample_rate`, planar.
#[derive(Debug, Clone, PartialEq)]
pub struct Rendered {
    pub sample_rate: u32,
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// `render` was called before these sources were added.
    MissingSources(Vec<u32>),
    /// `add_source` got audio for a source the project doesn't have.
    UnknownSource(u32),
    /// The project needs more engine clips or sources than the engine holds.
    TooLarge,
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::MissingSources(ids) => write!(f, "audio not loaded for sources {ids:?}"),
            RenderError::UnknownSource(id) => write!(f, "the project has no source {id}"),
            RenderError::TooLarge => write!(f, "the project is too large to render"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Where an engine clip's audio comes from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Audio {
    /// A project source, cropped to `kept.start..` (see [`Kept`]).
    Source(u32),
    /// A region rendered by Tune for a clip.
    Region { clip: u32, key: String },
}

/// One clip as the engine plays it (a project clip, or one segment of a tuned clip).
#[derive(Debug, Clone, PartialEq)]
struct EngineClip {
    track: u32,
    audio: Audio,
    start: u64,
    offset: u64,
    length: u64,
    gain: f32,
    fade_in: u64,
    fade_out: u64,
    /// Frames from `offset` on that the render reads (set by [`crop`]).
    read: u64,
}

/// Audio kept for one source or region: the frames from `first` on.
struct Kept {
    first: u64,
    channels: Vec<Vec<f32>>,
}

/// Renders a project offline. See the crate docs.
pub struct ProjectRender {
    project: Project,
    options: RenderOptions,
    needed: HashSet<u32>,
    added: HashSet<u32>,
    clips: Vec<EngineClip>,
    audio: HashMap<Audio, Kept>,
}

impl ProjectRender {
    pub fn new(project: Project, options: RenderOptions) -> Self {
        let range = options.range.clone();
        let needed = project
            .tracks
            .iter()
            .filter(|t| plays(t, &options))
            .flat_map(|t| &t.clips)
            .filter(|c| overlaps(c.start, c.length, &range))
            .map(|c| c.source_id)
            .collect();
        Self {
            project,
            options,
            needed,
            added: HashSet::new(),
            clips: Vec::new(),
            audio: HashMap::new(),
        }
    }

    /// Sources still to be added with [`ProjectRender::add_source`], in project order.
    pub fn missing_sources(&self) -> Vec<&Source> {
        self.project
            .sources
            .iter()
            .filter(|s| self.needed.contains(&s.id) && !self.added.contains(&s.id))
            .collect()
    }

    /// Hands over a source's decoded audio (planar, at the project rate). Tuned clips playing
    /// it are planned here, then only the frames the range needs are kept. Sources the range
    /// doesn't need are dropped at once.
    pub fn add_source(&mut self, id: u32, channels: Vec<Vec<f32>>) -> Result<(), RenderError> {
        if !self.project.sources.iter().any(|s| s.id == id) {
            return Err(RenderError::UnknownSource(id));
        }
        if !self.added.insert(id) {
            // Added again: forget what the first copy planned.
            self.clips.retain(|c| match &c.audio {
                Audio::Source(s) => *s != id,
                Audio::Region { clip, .. } => !self.project.tracks.iter().any(|t| {
                    t.clips
                        .iter()
                        .any(|pc| pc.id == *clip && pc.source_id == id)
                }),
            });
            self.audio
                .retain(|a, _| !matches!(a, Audio::Source(s) if *s == id));
        }
        if !self.needed.contains(&id) || channels.is_empty() || channels[0].is_empty() {
            return Ok(());
        }
        let rate = f64::from(self.project.sample_rate);
        let range = self.options.range.clone();
        let mut clips = Vec::new();
        let mut regions = Vec::new();
        for track in self
            .project
            .tracks
            .iter()
            .filter(|t| plays(t, &self.options))
        {
            for clip in track.clips.iter().filter(|c| c.source_id == id) {
                if !overlaps(clip.start, clip.length, &range) {
                    continue;
                }
                match &clip.tune {
                    None => clips.push(plain_clip(track, clip)),
                    Some(edits) => {
                        let session = TuneSession::open(channels.clone(), rate);
                        let plan = session.plan(&edits.notes, &HashSet::new());
                        clips.extend(tuned_clips(track, clip, &plan.segments, rate));
                        for (key, audio) in plan.new_regions {
                            regions.push((Audio::Region { clip: clip.id, key }, audio));
                        }
                    }
                }
            }
        }
        // Crop every engine clip to the range, then keep only what they read.
        let clips: Vec<EngineClip> = clips.into_iter().filter_map(|c| crop(c, &range)).collect();
        for (audio, channels) in regions {
            self.keep(&clips, audio, channels);
        }
        self.keep(&clips, Audio::Source(id), channels);
        self.clips.extend(clips);
        Ok(())
    }

    /// Keeps the part of `channels` that `clips` read, rebasing their offsets onto it.
    fn keep(&mut self, clips: &[EngineClip], audio: Audio, channels: Vec<Vec<f32>>) {
        let span = clips
            .iter()
            .filter(|c| c.audio == audio)
            .map(|c| c.offset..c.offset + c.read)
            .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end));
        let Some(span) = span else { return };
        let frames = channels.first().map_or(0, Vec::len) as u64;
        let (first, last) = (span.start.min(frames), span.end.min(frames));
        let channels = channels
            .into_iter()
            .map(|mut ch| {
                ch.truncate(last as usize);
                ch.drain(..first as usize);
                ch.shrink_to_fit();
                ch
            })
            .collect();
        self.audio.insert(audio, Kept { first, channels });
    }

    /// Frames of audio kept in memory, over all sources and regions (for tests and memory
    /// estimates).
    pub fn kept_frames(&self) -> u64 {
        self.audio
            .values()
            .map(|k| k.channels.first().map_or(0, Vec::len) as u64)
            .sum()
    }

    /// Renders the range. Every source the range needs must have been added.
    pub fn render(self) -> Result<Rendered, RenderError> {
        let missing: Vec<u32> = self.missing_sources().iter().map(|s| s.id).collect();
        if !missing.is_empty() {
            return Err(RenderError::MissingSources(missing));
        }
        if self.clips.len() > MAX_CLIPS || self.audio.len() > MAX_SOURCES {
            return Err(RenderError::TooLarge);
        }
        let Self {
            project,
            options,
            clips,
            audio,
            ..
        } = self;
        let rate = project.sample_rate;
        let (mut engine, ctl) = Engine::new(rate as f32);
        let mut feed = Feed {
            engine: &mut engine,
            ctl,
        };

        // Audio: sources and regions, numbered from 1 (0 means "no source" in SetClip).
        let mut ids: HashMap<Audio, (u32, u64)> = HashMap::new();
        for (n, (key, kept)) in audio.into_iter().enumerate() {
            let id = n as u32 + 1;
            ids.insert(key, (id, kept.first));
            feed.source(id, Arc::new(AudioBuffer::new(kept.channels)));
        }

        feed.command(Command::SetTempo { bpm: project.tempo });
        feed.command(Command::SetMetronome {
            enabled: false,
            gain: 0.0,
            beats_per_bar: project.time_signature.numerator,
        });
        feed.command(Command::SetLoop {
            enabled: false,
            start: 0,
            end: 0,
        });
        feed.command(Command::SetMasterGain {
            gain: project.master_gain,
        });
        for track in &project.tracks {
            let solo = options
                .solo
                .as_ref()
                .map_or(track.solo, |s| s.contains(&track.id));
            feed.command(Command::AddTrack { track: track.id });
            feed.command(Command::SetTrackGain {
                track: track.id,
                gain: track.gain,
            });
            feed.command(Command::SetTrackPan {
                track: track.id,
                pan: track.pan,
            });
            feed.command(Command::SetTrackMute {
                track: track.id,
                mute: track.mute,
            });
            feed.command(Command::SetTrackSolo {
                track: track.id,
                solo,
            });
        }
        // Routing once every track exists, as EngineSync does.
        for track in &project.tracks {
            feed.command(Command::SetTrackOutput {
                track: track.id,
                output: track.output.unwrap_or(MASTER_TRACK),
            });
            for (index, send) in track.sends.iter().take(MAX_SENDS).enumerate() {
                feed.command(Command::SetSend {
                    track: track.id,
                    index: index as u32,
                    enabled: true,
                    target: send.target,
                    gain: send.gain,
                    pre: send.pre,
                });
            }
        }
        if options.master_inserts {
            feed.devices(MASTER_TRACK, &project.master_inserts);
        }
        for track in &project.tracks {
            feed.devices(track.id, &track.inserts);
            for lane in &track.automation {
                if lane.points.is_empty() {
                    continue;
                }
                let Some(target) = lane_target(track, &lane.target) else {
                    continue;
                };
                let envelope = Envelope::new(lane.points.iter().map(|p| (p.frame, p.value)));
                feed.automation(lane.id, track.id, target, envelope);
            }
        }
        for (n, clip) in clips.iter().enumerate() {
            let Some(&(source, first)) = ids.get(&clip.audio) else {
                continue;
            };
            feed.command(Command::SetClip {
                clip: n as u32 + 1,
                track: clip.track,
                source,
                start: clip.start,
                offset: clip.offset - first,
                length: clip.length,
                gain: clip.gain,
                fade_in: clip.fade_in,
                fade_out: clip.fade_out,
            });
        }
        feed.command(Command::Seek {
            frame: options.range.start,
        });
        feed.command(Command::Play);

        let frames = options.range.end.saturating_sub(options.range.start) as usize;
        let mut left = Vec::with_capacity(frames);
        let mut right = Vec::with_capacity(frames);
        let mut buf = vec![0.0f32; CHUNK_FRAMES * 2];
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(CHUNK_FRAMES);
            feed.engine.process(&mut buf[..n * 2], 2);
            while feed.ctl.poll_event().is_some() {}
            for f in buf[..n * 2].as_chunks::<2>().0 {
                left.push(f[0]);
                right.push(f[1]);
            }
            done += n;
        }
        Ok(Rendered {
            sample_rate: rate,
            left,
            right,
        })
    }
}

/// Sends everything to the engine, letting it drain its queue whenever the queue is full.
struct Feed<'a> {
    engine: &'a mut Engine,
    ctl: EngineController,
}

impl Feed<'_> {
    /// Applies queued messages without rendering anything.
    fn drain(&mut self) {
        self.engine.process(&mut [], 2);
    }

    fn command(&mut self, mut command: Command) {
        while let Err(back) = self.ctl.queue(command) {
            self.drain();
            command = back;
        }
    }

    fn source(&mut self, id: u32, mut buffer: Arc<AudioBuffer>) {
        while let Err(back) = self.ctl.add_source(id, buffer) {
            self.drain();
            buffer = back;
        }
    }

    fn automation(&mut self, lane: u32, track: u32, target: AutomationTarget, envelope: Envelope) {
        while !self
            .ctl
            .set_automation(lane, track, target, envelope.clone())
        {
            self.drain();
        }
    }

    /// Adds an insert chain. Devices of unknown kinds are left out, as in EngineSync.
    fn devices(&mut self, owner: u32, chain: &[project::Device]) {
        let known = chain
            .iter()
            .filter_map(|d| device_kind(&d.kind).map(|k| (d, k)));
        for (position, (device, kind)) in known.enumerate() {
            self.command(Command::AddDevice {
                device: device.id,
                track: owner,
                position: position as u32,
                kind: kind.code(),
            });
            while !self.ctl.create_device(device.id, kind.code()) {
                self.drain();
            }
            if device.bypass {
                self.command(Command::SetDeviceBypass {
                    device: device.id,
                    bypass: true,
                });
            }
            for (i, param) in kind.params().iter().enumerate() {
                let value = device
                    .params
                    .get(param.id)
                    .copied()
                    .unwrap_or(param.default);
                if value != param.default {
                    self.command(Command::SetDeviceParam {
                        device: device.id,
                        param: i as u32,
                        value,
                    });
                }
            }
        }
    }
}

/// End of the last clip, in project frames.
pub fn project_end(project: &Project) -> u64 {
    project
        .tracks
        .iter()
        .flat_map(|t| &t.clips)
        .map(|c| c.start + c.length)
        .max()
        .unwrap_or(0)
}

/// The built-in device kind with this saved id.
pub fn device_kind(id: &str) -> Option<DeviceKind> {
    DeviceKind::ALL.iter().copied().find(|k| k.id() == id)
}

/// Whether a track can be heard at all with these options (only to skip loading audio; the
/// engine still applies mute and solo, including solo through buses).
fn plays(track: &Track, options: &RenderOptions) -> bool {
    !track.mute || options.solo.as_ref().is_some_and(|s| s.contains(&track.id))
}

fn overlaps(start: u64, length: u64, range: &Range<u64>) -> bool {
    length > 0 && start < range.end && start + length > range.start
}

fn plain_clip(track: &Track, clip: &Clip) -> EngineClip {
    EngineClip {
        track: track.id,
        audio: Audio::Source(clip.source_id),
        start: clip.start,
        offset: clip.offset,
        length: clip.length,
        gain: clip.gain,
        fade_in: clip.fade_in,
        fade_out: clip.fade_out,
        read: clip.length,
    }
}

/// The engine clips of a tuned clip, exactly as `EngineSync.clipCommands` builds them:
/// original segments play the source, rendered ones their region; neighbours overlap by a
/// crossfade and everything is cut to the clip's window.
fn tuned_clips(
    track: &Track,
    clip: &Clip,
    segments: &[PlannedSegment],
    rate: f64,
) -> Vec<EngineClip> {
    let window_start = clip.offset as i64;
    let window_end = (clip.offset + clip.length) as i64;
    let half = ((CROSSFADE * rate) / 2.0).round() as i64;
    let last = segments.len().saturating_sub(1);
    let mut out = Vec::new();
    for (i, seg) in segments.iter().enumerate() {
        let (from, to, audio, base) = match seg {
            PlannedSegment::Original { start, end } => {
                let (s, e) = (*start as i64, *end as i64);
                let from = if i > 0 { s - half } else { s };
                let to = if i < last { e + half } else { e };
                (from, to, Audio::Source(clip.source_id), 0)
            }
            PlannedSegment::Rendered {
                render_start,
                render_end,
                key,
                ..
            } => (
                *render_start as i64,
                *render_end as i64,
                Audio::Region {
                    clip: clip.id,
                    key: key.clone(),
                },
                *render_start as i64,
            ),
        };
        let a = from.max(window_start);
        let b = to.min(window_end);
        if b <= a {
            continue;
        }
        let fade_in = if a == window_start {
            clip.fade_in as i64
        } else if a == from && i > 0 {
            2 * half
        } else {
            0
        };
        let fade_out = if b == window_end {
            clip.fade_out as i64
        } else if b == to && i < last {
            2 * half
        } else {
            0
        };
        out.push(EngineClip {
            track: track.id,
            audio,
            start: (clip.start as i64 + (a - window_start)) as u64,
            offset: (a - base) as u64,
            length: (b - a) as u64,
            gain: clip.gain,
            fade_in: fade_in as u64,
            fade_out: fade_out as u64,
            read: (b - a) as u64,
        });
    }
    out
}

/// Drops a clip outside `range` and shortens one that starts before it, when that changes
/// nothing audible: the engine's fades depend only on the position inside the clip and its
/// length, so the head can go once the fade-in is over and the fade-out hasn't begun. Its
/// end stays put; `read` marks how much of it the range reads.
fn crop(mut clip: EngineClip, range: &Range<u64>) -> Option<EngineClip> {
    if !overlaps(clip.start, clip.length, range) {
        return None;
    }
    // The fades the engine will actually use (it shortens them to fit the clip).
    let fade_in = clip.fade_in.min(clip.length);
    let fade_out = clip.fade_out.min(clip.length - fade_in);
    let cut = range.start.saturating_sub(clip.start);
    if cut > 0 && cut >= fade_in && cut <= clip.length - fade_out {
        clip.start += cut;
        clip.offset += cut;
        clip.length -= cut;
        clip.fade_in = 0;
        clip.fade_out = fade_out;
    }
    clip.read = range.end.saturating_sub(clip.start).min(clip.length);
    Some(clip)
}

/// The engine target of an automation lane, or `None` if it can't be resolved.
fn lane_target(track: &Track, target: &LaneTarget) -> Option<AutomationTarget> {
    match target {
        LaneTarget::Volume => Some(AutomationTarget::Volume),
        LaneTarget::Pan => Some(AutomationTarget::Pan),
        LaneTarget::Send { send } => {
            let index = track.sends.iter().position(|s| s.id == *send)?;
            (index < MAX_SENDS).then_some(AutomationTarget::Send(index as u32))
        }
        LaneTarget::Param { device, param } => {
            let d = track.inserts.iter().find(|d| d.id == *device)?;
            let kind = device_kind(&d.kind)?;
            let index = kind.params().iter().position(|p| p.id == param)?;
            Some(AutomationTarget::Param {
                device: *device,
                param: index as u32,
            })
        }
    }
}
