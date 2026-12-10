//! Comparison-only native integer drive/brake memory. Never live handling.
//!
//! Provenance and bounded observations: docs/testing/epic01-completion/
//! reference-drive-brake-oracle. Native channels are not SI forces or time.
use super::CalibratedSpec;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct State {
    pub memory: i32,
    pub output: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Mode {
    Release,
    Throttle,
    Brake,
}

/// Explicit caller facts, not a game-state ABI or a SPEC table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub native_step: i32,
    pub scalar_speed: i32,
    pub coefficient: i32,
    pub flags: u8,
    pub output_inhibit: bool,
    pub selected_player: bool,
    pub counter: i32,
    pub special_mode: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    Flags,
    SpecialMode,
    NativeStep,
    InputBits,
}

impl Frame {
    fn validate(self) -> Result<(), Unsupported> {
        if self.flags & !0x10 != 0 {
            return Err(Unsupported::Flags);
        }
        if self.special_mode != 0 {
            return Err(Unsupported::SpecialMode);
        }
        if !(0..=2).contains(&self.native_step) {
            return Err(Unsupported::NativeStep);
        }
        Ok(())
    }
}

/// One supported native dispatch. All arithmetic intentionally wraps to32bits.
/// Unsupported branches fail explicitly; no renderer, input, body or clock writes.
pub fn step_mode(
    state: State,
    spec: &CalibratedSpec,
    frame: Frame,
    mode: Mode,
) -> Result<State, Unsupported> {
    frame.validate()?;
    Ok(match mode {
        Mode::Throttle => throttle(state, spec, frame, spec.drive_target),
        Mode::Brake => brake(state, spec, frame, spec.brake_target),
        Mode::Release if state.memory < 0 => brake(state, spec, frame, 0),
        Mode::Release => throttle(state, spec, frame, 0),
    })
}

/// Normal caller bits0..3: throttle is applied before brake when both are set.
/// Bitmask3 is never passed as a dispatcher mode. Excluded flag0x20 means the
/// caller's flag-clear helper has no side effect in this supported subset.
pub fn step_inputs(
    state: State,
    spec: &CalibratedSpec,
    frame: Frame,
    bits: u8,
) -> Result<State, Unsupported> {
    frame.validate()?;
    if bits & !3 != 0 {
        return Err(Unsupported::InputBits);
    }
    let state = if bits & 1 != 0 {
        step_mode(state, spec, frame, Mode::Throttle)?
    } else {
        state
    };
    if bits & 2 != 0 {
        step_mode(state, spec, frame, Mode::Brake)
    } else if bits & 1 == 0 {
        step_mode(state, spec, frame, Mode::Release)
    } else {
        Ok(state)
    }
}

fn throttle(state: State, spec: &CalibratedSpec, frame: Frame, requested: i32) -> State {
    if frame.flags & 0x10 != 0 || (frame.selected_player && frame.counter > 0) {
        return brake(state, spec, frame, spec.brake_target);
    }
    let target = requested.min(spec.drive_target);
    let mut memory = state.memory;
    if memory < target {
        let rate = frame.native_step.wrapping_mul(spec.drive_rise);
        memory = if target.wrapping_sub(memory) <= rate {
            target
        } else {
            memory.wrapping_add(rate)
        };
    } else if memory > target {
        let rate = frame.native_step.wrapping_mul(spec.drive_return);
        memory = if memory.wrapping_sub(target) <= rate {
            target
        } else {
            memory.wrapping_sub(rate)
        };
    }
    let output = if frame.output_inhibit {
        0
    } else if memory > 0 {
        frame.coefficient.wrapping_mul(memory) >> 16
    } else {
        memory >> 8
    };
    State { memory, output }
}

fn brake(state: State, spec: &CalibratedSpec, frame: Frame, requested: i32) -> State {
    if frame.scalar_speed == 0 {
        return State::default();
    }
    let target = if frame.flags & 0x10 != 0 {
        let scaled = spec.brake_target.wrapping_shl(7).wrapping_mul(3);
        scaled.wrapping_add(if scaled < 0 { 255 } else { 0 }) >> 8
    } else {
        requested.max(spec.brake_target)
    };
    let mut memory = state.memory;
    if memory < target {
        let rate = frame.native_step.wrapping_mul(spec.brake_return);
        memory = if memory.wrapping_sub(target) <= rate {
            target
        } else {
            memory.wrapping_sub(rate)
        };
    } else if memory > target {
        let rate = frame.native_step.wrapping_mul(spec.brake_rise);
        // Native compares current memory, not the target gap, on this branch.
        memory = if memory <= rate {
            target
        } else {
            memory.wrapping_add(rate)
        };
    }
    let output = if frame.scalar_speed < 0 {
        memory.wrapping_neg() >> 8
    } else {
        memory >> 8
    };
    State { memory, output }
}

#[cfg(test)]
mod tests;
