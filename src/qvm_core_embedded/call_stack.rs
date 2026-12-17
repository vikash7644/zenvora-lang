use super::{
    error::{VmError, VmResult},
    limits::Limits,
};

/// A single activation record for a QVM function invocation.
///
/// Instruction-pointer and stack offsets are absolute positions in the
/// current program/operand stack. Argument binding and return-value transfer
/// are performed by the VM execution loop, not by this storage type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallFrame {
    pub return_ip: usize,
    pub stack_base: usize,
    pub local_base: usize,
    pub argument_count: usize,
    /// Whether the caller expects a value from this invocation.
    pub returns_value: bool,
}

/// Bounded last-in-first-out storage for nested function activations.
#[derive(Debug, Clone)]
pub struct CallStack {
    frames: Vec<CallFrame>,
    max_depth: usize,
}

impl CallStack {
    pub fn new(limits: &Limits) -> Self {
        Self {
            frames: Vec::new(),
            max_depth: limits.max_call_depth,
        }
    }

    pub fn depth(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn current(&self) -> Option<&CallFrame> {
        self.frames.last()
    }

    pub fn push(&mut self, frame: CallFrame) -> VmResult<()> {
        if self.frames.len() >= self.max_depth {
            return Err(VmError::ResourceLimit {
                resource: "call depth",
                limit: self.max_depth,
            });
        }
        self.frames.push(frame);
        Ok(())
    }

    /// Remove and return the active frame. A return with no caller is invalid.
    pub fn pop(&mut self) -> VmResult<CallFrame> {
        self.frames.pop().ok_or_else(|| {
            VmError::InvalidProgram("return executed without an active call frame".into())
        })
    }
}
