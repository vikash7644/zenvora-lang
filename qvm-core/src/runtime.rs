//! Bounded runtime value and operand-stack primitives shared by QORVYNT VM hosts.
//! This module is host-agnostic and has no filesystem or I/O dependencies.

use std::collections::HashMap;

use crate::Value;

pub const MAX_VALUE_DEPTH: usize = 256;
pub const MAX_VALUE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_STACK_VALUE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_RUNTIME_STATE_BYTES: usize = 64 * 1024 * 1024;

/// Render a runtime value using the language's stable display representation.
pub fn value_to_string(value: &Value) -> String {
    match value {
        Value::Int(n) => n.to_string(),
        Value::Str(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(value_to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Map(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(|(k, v)| format!("\"{}\": {}", k, value_to_string(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Return the maximum nesting depth of a value (scalars have depth zero).
pub fn value_depth(value: &Value) -> usize {
    match value {
        Value::Int(_) | Value::Str(_) | Value::Bool(_) => 0,
        Value::Array(items) => 1 + items.iter().map(value_depth).max().unwrap_or(0),
        Value::Map(items) => 1 + items.values().map(value_depth).max().unwrap_or(0),
    }
}

/// Estimate heap usage for a value, saturating rather than overflowing.
pub fn value_size(value: &Value) -> usize {
    match value {
        Value::Int(_) => std::mem::size_of::<i64>(),
        Value::Bool(_) => std::mem::size_of::<bool>(),
        Value::Str(text) => text.len(),
        Value::Array(items) => items.iter().map(value_size).fold(
            items.len().saturating_mul(std::mem::size_of::<Value>()),
            |total, size| total.saturating_add(size),
        ),
        Value::Map(items) => items
            .iter()
            .map(|(key, value)| key.len().saturating_add(value_size(value)))
            .fold(items.len().saturating_mul(64), |total, size| {
                total.saturating_add(size)
            }),
    }
}

/// Reject values whose nesting or estimated size exceed the runtime budget.
pub fn ensure_value_depth(value: &Value) -> Result<(), String> {
    let depth = value_depth(value);
    if depth > MAX_VALUE_DEPTH {
        return Err(format!(
            "value nesting exceeds safety limit ({MAX_VALUE_DEPTH} levels)"
        ));
    }
    let size = value_size(value);
    if size > MAX_VALUE_BYTES {
        return Err(format!(
            "value exceeds estimated memory safety budget ({MAX_VALUE_BYTES} bytes)"
        ));
    }
    Ok(())
}

/// Push a value while maintaining the bounded operand-stack byte estimate.
pub fn push_stack_value(
    stack: &mut Vec<Value>,
    stack_bytes: &mut usize,
    value: Value,
) -> Result<(), String> {
    let size = value_size(&value);
    let next_size = stack_bytes.saturating_add(size);
    if next_size > MAX_STACK_VALUE_BYTES {
        return Err(format!(
            "operand stack values exceed safety limit ({MAX_STACK_VALUE_BYTES} bytes)"
        ));
    }
    stack.push(value);
    *stack_bytes = next_size;
    Ok(())
}

/// Pop a value while keeping the operand-stack byte estimate synchronized.
pub fn pop_stack_value(
    stack: &mut Vec<Value>,
    stack_bytes: &mut usize,
    underflow: &str,
) -> Result<Value, String> {
    let value = stack.pop().ok_or_else(|| underflow.to_string())?;
    *stack_bytes = stack_bytes.saturating_sub(value_size(&value));
    Ok(value)
}

pub fn binding_size(name: &str, value: &Value) -> usize {
    name.len()
        .saturating_add(64)
        .saturating_add(value_size(value))
}

pub fn binding_map_size(bindings: &HashMap<String, Value>) -> usize {
    bindings
        .iter()
        .map(|(name, value)| binding_size(name, value))
        .fold(0usize, |total, size| total.saturating_add(size))
}

pub fn runtime_state_bytes_after_sizes(
    current: usize,
    old_size: usize,
    new_size: usize,
) -> Result<usize, String> {
    let next = current.saturating_sub(old_size).saturating_add(new_size);
    if next > MAX_RUNTIME_STATE_BYTES {
        return Err(format!("live variable/call-frame values exceed safety limit ({MAX_RUNTIME_STATE_BYTES} estimated bytes)"));
    }
    Ok(next)
}

pub fn runtime_state_bytes_after_update(
    current: usize,
    name: &str,
    old: Option<&Value>,
    new: &Value,
) -> Result<usize, String> {
    let old_size = old.map(|value| binding_size(name, value)).unwrap_or(0);
    runtime_state_bytes_after_sizes(current, old_size, binding_size(name, new))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Value;
    use std::collections::BTreeMap;

    #[test]
    fn stack_accounting_tracks_nested_values() {
        let value = Value::Array(vec![Value::Int(1), Value::Str("qv".into())]);
        let expected = value_size(&value);
        let mut stack = Vec::new();
        let mut bytes = 0;
        push_stack_value(&mut stack, &mut bytes, value.clone()).unwrap();
        assert_eq!(bytes, expected);
        assert_eq!(
            pop_stack_value(&mut stack, &mut bytes, "underflow").unwrap(),
            value
        );
        assert_eq!(bytes, 0);
    }

    #[test]
    fn value_depth_and_size_limits_are_enforced() {
        let mut value = Value::Int(1);
        for _ in 0..=MAX_VALUE_DEPTH {
            value = Value::Array(vec![value]);
        }
        assert!(ensure_value_depth(&value).unwrap_err().contains("nesting"));
    }

    #[test]
    fn state_budget_uses_saturating_accounting() {
        assert!(runtime_state_bytes_after_sizes(MAX_RUNTIME_STATE_BYTES, 0, 1).is_err());
        let mut bindings = HashMap::new();
        bindings.insert("x".to_string(), Value::Map(BTreeMap::new()));
        assert_eq!(
            binding_map_size(&bindings),
            binding_size("x", bindings.get("x").unwrap())
        );
    }
}
