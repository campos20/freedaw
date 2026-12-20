//! FreeDAW's AI assistant, platform-agnostic: it runs natively on desktop and in
//! `worker-wasm` on the web.
//!
//! The assistant never renders audio itself. It measures ([`analysis`]), compares what it
//! hears with a [`template::Template`], and proposes a [`Suggestion`]: changes made of
//! built-in devices and mixer values that the UI previews and applies as one undoable step.
//! Model-based features (desktop only) feed the same suggestions.

pub mod analysis;
pub mod chain;
pub mod job;
pub mod master;
pub mod suggestion;
pub mod template;

pub use analysis::{Analysis, analyze};
pub use job::{Job, JobRequest, JobResult};
pub use suggestion::{
    Applied, ChainOwner, Change, Checked, DeviceSpec, Message, SendSpec, Suggestion, TrackRef,
    apply, validate,
};
pub use template::{Template, TemplateError};

use engine_core::devices::DeviceKind;

/// The built-in device kind with this saved id (`"eq"`, `"compressor"`, …).
pub fn device_kind(id: &str) -> Option<DeviceKind> {
    DeviceKind::ALL.iter().copied().find(|k| k.id() == id)
}
