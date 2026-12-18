use super::{
    error::{VmError, VmResult},
    limits::{Limits, MAX_VALUE_DEPTH},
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

        let (estimated_size, nesting_depth) = value.estimated_size_and_depth();
        if nesting_depth > MAX_VALUE_DEPTH {
            return Err(VmError::ResourceLimit {
                resource: "value nesting depth",
                limit: MAX_VALUE_DEPTH,
            });
        }
        if estimated_size > limits.max_string_bytes {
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

#[cfg(test)]
mod tests {
    use super::super::error::VmError;
    use super::*;

    #[test]
    fn rejects_values_over_the_runtime_nesting_limit() {
        let mut value = Value::Null;
        for _ in 0..MAX_VALUE_DEPTH {
            value = Value::Array(vec![value]);
        }
        let mut stack = ValueStack::new();
        let error = stack.push(value, &Limits::default(), 0).unwrap_err();
        assert_eq!(
            error,
            VmError::ResourceLimit {
                resource: "value nesting depth",
                limit: MAX_VALUE_DEPTH,
            }
        );
    }

    #[test]
    fn accepts_values_at_the_runtime_nesting_limit() {
        let mut value = Value::Null;
        for _ in 0..(MAX_VALUE_DEPTH - 1) {
            value = Value::Array(vec![value]);
        }
        let mut stack = ValueStack::new();
        assert!(stack.push(value, &Limits::default(), 0).is_ok());
    }
}
