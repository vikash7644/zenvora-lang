//! Runtime value accounting and operand-stack safety primitives.
//!
//! These helpers are shared by the reference CLI and future standalone QVM
//! runners. Limits intentionally match the current CLI safety contract.

use crate::Value;
use std::collections::HashMap;

pub const MAX_VALUE_DEPTH: usize = 256;
pub const MAX_VALUE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_STACK_VALUE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_RUNTIME_STATE_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_COLLECTION_ITEMS: usize = 100_000;

/// Return the maximum collection nesting depth of a runtime value.
pub fn value_depth(value: &Value) -> usize {
    match value {
        Value::Int(_) | Value::Str(_) | Value::Bool(_) => 0,
        Value::Array(items) => 1 + items.iter().map(value_depth).max().unwrap_or(0),
        Value::Map(items) => 1 + items.values().map(value_depth).max().unwrap_or(0),
    }
}

/// Estimate the heap bytes represented by a runtime value.
pub fn value_size(value: &Value) -> usize {
    match value {
        Value::Int(_) => std::mem::size_of::<i64>(),
        Value::Bool(_) => std::mem::size_of::<bool>(),
        Value::Str(text) => text.len(),
        Value::Array(items) => items.iter().map(value_size).fold(
            items.len().saturating_mul(std::mem::size_of::<Value>()),
            |total, size| total.saturating_add(size),
        ),
        Value::Map(items) => items.iter().map(|(key, value)| key.len().saturating_add(value_size(value))).fold(
            items.len().saturating_mul(64),
            |total, size| total.saturating_add(size),
        ),
    }
}

/// Reject values whose nesting or estimated memory use exceeds QVM limits.
pub fn ensure_value_depth(value: &Value) -> Result<(), String> {
    let depth = value_depth(value);
    if depth > MAX_VALUE_DEPTH {
        return Err(format!("value nesting exceeds safety limit ({MAX_VALUE_DEPTH} levels)"));
    }
    let size = value_size(value);
    if size > MAX_VALUE_BYTES {
        return Err(format!("value exceeds estimated memory safety budget ({MAX_VALUE_BYTES} bytes)"));
    }
    Ok(())
}

/// Push a value while maintaining the operand stack's estimated byte budget.
pub fn push_stack_value(stack: &mut Vec<Value>, stack_bytes: &mut usize, value: Value) -> Result<(), String> {
    let size = value_size(&value);
    let next_size = stack_bytes.saturating_add(size);
    if next_size > MAX_STACK_VALUE_BYTES {
        return Err(format!("operand stack values exceed safety limit ({MAX_STACK_VALUE_BYTES} bytes)"));
    }
    stack.push(value);
    *stack_bytes = next_size;
    Ok(())
}

/// Pop a value and keep the operand stack's byte accounting synchronized.
pub fn pop_stack_value(stack: &mut Vec<Value>, stack_bytes: &mut usize, underflow: &str) -> Result<Value, String> {
    let value = stack.pop().ok_or_else(|| underflow.to_string())?;
    *stack_bytes = stack_bytes.saturating_sub(value_size(&value));
    Ok(value)
}




/// Ensure inserting a new map key will not exceed the collection item limit.
pub fn check_map_capacity(items: &std::collections::BTreeMap<String, Value>, key: &str) -> Result<(), String> {
    if !items.contains_key(key) && items.len() >= MAX_COLLECTION_ITEMS {
        return Err(format!("map exceeds safety limit ({MAX_COLLECTION_ITEMS} items)"));
    }
    Ok(())
}

/// Assign an indexed array element or map entry with collection capacity checks.
pub fn set_indexed_value(collection: &mut Value, index: Value, value: Value) -> Result<(), String> {
    match (collection, index) {
        (Value::Array(items), Value::Int(index)) if index >= 0 => {
            let slot = items.get_mut(index as usize).ok_or_else(|| format!("array index {index} out of bounds"))?;
            *slot = value;
            Ok(())
        }
        (Value::Array(_), Value::Int(index)) => Err(format!("array index {index} out of bounds")),
        (Value::Array(_), _) => Err("type error: array index must be an integer".into()),
        (Value::Map(items), Value::Str(key)) => {
            check_map_capacity(items, &key)?;
            items.insert(key, value);
            Ok(())
        }
        (Value::Map(_), _) => Err("type error: map index must be a string".into()),
        _ => Err("type error: indexed assignment expects an array or map".into()),
    }
}

/// Format a runtime value using QORVYNT's display representation.
pub fn value_to_string(value: &Value) -> String {
    match value {
        Value::Int(n) => n.to_string(),
        Value::Str(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => format!("[{}]", items.iter().map(value_to_string).collect::<Vec<_>>().join(", ")),
        Value::Map(items) => format!("{{{}}}", items.iter().map(|(k, v)| format!("\"{}\": {}", k, value_to_string(v))).collect::<Vec<_>>().join(", ")),
    }
}

/// Estimate the memory budget for one named variable binding.
pub fn binding_size(name: &str, value: &Value) -> usize {
    name.len().saturating_add(64).saturating_add(value_size(value))
}

/// Estimate the total memory budget for a variable environment.
pub fn binding_map_size(bindings: &HashMap<String, Value>) -> usize {
    bindings.iter().map(|(name, value)| binding_size(name, value))
        .fold(0usize, |total, size| total.saturating_add(size))
}

/// Update a running state budget after replacing a binding.
pub fn runtime_state_bytes_after_sizes(current: usize, old_size: usize, new_size: usize) -> Result<usize, String> {
    let next = current.saturating_sub(old_size).saturating_add(new_size);
    if next > MAX_RUNTIME_STATE_BYTES {
        return Err(format!("live variable/call-frame values exceed safety limit ({MAX_RUNTIME_STATE_BYTES} estimated bytes)"));
    }
    Ok(next)
}

/// Update a running state budget after inserting or replacing a variable.
pub fn runtime_state_bytes_after_update(current: usize, name: &str, old: Option<&Value>, new: &Value) -> Result<usize, String> {
    let old_size = old.map(|value| binding_size(name, value)).unwrap_or(0);
    runtime_state_bytes_after_sizes(current, old_size, binding_size(name, new))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_accounting_tracks_push_and_pop() {
        let mut stack = Vec::new();
        let mut bytes = 0;
        push_stack_value(&mut stack, &mut bytes, Value::Int(42)).unwrap();
        assert_eq!(bytes, std::mem::size_of::<i64>());
        assert_eq!(pop_stack_value(&mut stack, &mut bytes, "underflow").unwrap(), Value::Int(42));
        assert_eq!(bytes, 0);
    }

    #[test]
    fn failed_pop_does_not_change_accounting() {
        let mut stack = Vec::new();
        let mut bytes = 7;
        assert_eq!(pop_stack_value(&mut stack, &mut bytes, "empty").unwrap_err(), "empty");
        assert_eq!(bytes, 7);
    }

    #[test]
    fn variable_state_budget_tracks_insert_and_replace() {
        let value = Value::Str("first".to_owned());
        let first = runtime_state_bytes_after_update(0, "item", None, &value).unwrap();
        assert_eq!(first, binding_size("item", &value));

        let replacement = Value::Str("replacement".to_owned());
        let next = runtime_state_bytes_after_update(first, "item", Some(&value), &replacement).unwrap();
        assert_eq!(next, binding_size("item", &replacement));
    }

    #[test]
    fn variable_state_budget_rejects_limit_overflow() {
        let error = runtime_state_bytes_after_sizes(MAX_RUNTIME_STATE_BYTES, 0, 1).unwrap_err();
        assert!(error.contains("live variable/call-frame values exceed safety limit"));
    }

    #[test]
    fn indexed_assignment_updates_arrays_and_maps() {
        let mut array = Value::Array(vec![Value::Int(1)]);
        set_indexed_value(&mut array, Value::Int(0), Value::Int(9)).unwrap();
        assert_eq!(array, Value::Array(vec![Value::Int(9)]));

        let mut map = Value::Map(std::collections::BTreeMap::new());
        set_indexed_value(&mut map, Value::Str("k".to_owned()), Value::Bool(true)).unwrap();
        assert_eq!(map, Value::Map(std::collections::BTreeMap::from([
            ("k".to_owned(), Value::Bool(true)),
        ])));
    }

    #[test]
    fn values_have_stable_display_format() {
        let value = Value::Array(vec![Value::Int(3), Value::Str("qv".to_owned())]);
        assert_eq!(value_to_string(&value), "[3, qv]");
    }

    #[test]
    fn nested_values_are_depth_checked() {
        let value = Value::Array(vec![Value::Map(std::collections::BTreeMap::from([
            ("nested".to_owned(), Value::Array(vec![Value::Bool(true)])),
        ]))]);
        assert_eq!(value_depth(&value), 3);
        ensure_value_depth(&value).unwrap();
    }
}

