use crate::{
    error::{VmError, VmResult},
    limits::Limits,
    value::Value,
};

#[derive(Debug, Clone, Default)]
pub struct ValueStack {
    values: Vec<Value>,
}
impl ValueStack {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    pub fn push(&mut self, value: Value, limits: &Limits, ip: usize) -> VmResult<()> {
        if self.values.len() >= limits.max_stack {
            return Err(VmError::ResourceLimit {
                resource: "operand stack",
                limit: limits.max_stack,
            });
        }
        if value.estimated_size() > limits.max_string_bytes {
            return Err(VmError::ResourceLimit {
                resource: "value bytes",
                limit: limits.max_string_bytes,
            });
        }
        self.values.push(value);
        let _ = ip;
        Ok(())
    }
    pub fn pop(&mut self, ip: usize) -> VmResult<Value> {
        self.values.pop().ok_or(VmError::StackUnderflow {
            needed: 1,
            available: 0,
            ip,
        })
    }
    pub fn peek(&self, ip: usize) -> VmResult<&Value> {
        self.values.last().ok_or(VmError::StackUnderflow {
            needed: 1,
            available: 0,
            ip,
        })
    }
    pub fn truncate(&mut self, len: usize) {
        self.values.truncate(len);
    }
}
