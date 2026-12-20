//! Runs an insert chain of built-in devices over a buffer, exactly as the engine would: same
//! DSP, parameters set before the first block, audio processed in the engine's
//! [`CONTROL_FRAMES`] grid counted from the first frame. A prediction made here therefore
//! matches what the project plays once the chain is applied.

use engine_core::CONTROL_FRAMES;
use engine_core::devices::{self, ProcessContext};

use crate::suggestion::DeviceSpec;

/// Processes `left`/`right` in place through `chain` at `rate`. Unknown device kinds and
/// bypassed devices pass audio through, unknown parameters are ignored, values are clamped.
pub fn process(chain: &[DeviceSpec], left: &mut [f32], right: &mut [f32], rate: f64, tempo: f64) {
    let n = left.len().min(right.len());
    let ctx = ProcessContext { tempo };
    for spec in chain.iter().filter(|d| !d.bypass) {
        let Some(kind) = crate::device_kind(&spec.kind) else {
            continue;
        };
        let mut device = devices::create(kind, rate);
        for (i, param) in kind.params().iter().enumerate() {
            if let Some(&value) = spec.params.get(param.id) {
                device.set_param(i, param.clamp(value));
            }
        }
        let mut a = 0;
        while a < n {
            let b = n.min(a + CONTROL_FRAMES - a % CONTROL_FRAMES);
            device.process(&mut left[a..b], &mut right[a..b], &ctx);
            a = b;
        }
    }
}
