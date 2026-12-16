//! Bounded runtime value and operand-stack primitives shared by QORVYNT VM hosts.
//! This module is host-agnostic and has no filesystem or I/O dependencies.

use std::collections::HashMap;

use crate::Value;

pub const MAX_VALUE_DEPTH: usize = 256;
pub const MAX_VALUE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_STACK_VALUE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_STACK_VALUES: usize = 65_536;
pub const MAX_RUNTIME_STATE_BYTES: usize = 64 * 1024 * 1024;

pub const MAX_CALL_DEPTH: usize = 1_024;

/// Operand stack with centralized memory accounting and underflow handling.
#[derive(Debug, Default)]
pub struct OperandStack {
    values: Vec<Value>,
    bytes: usize,
}

impl OperandStack {
    pub fn push(&mut self, value: Value) -> Result<(), String> {
        if self.values.len() >= MAX_STACK_VALUES {
            return Err(format!(
                "operand stack exceeds safety limit ({MAX_STACK_VALUES} values)"
            ));
        }
        let size = value_size(&value);
        let next = self.bytes.saturating_add(size);
        if next > MAX_STACK_VALUE_BYTES {
            return Err(format!(
                "operand stack values exceed safety limit ({MAX_STACK_VALUE_BYTES} bytes)"
            ));
        }
        self.values.push(value);
        self.bytes = next;
        Ok(())
    }

    pub fn pop(&mut self, underflow: &str) -> Result<Value, String> {
        let value = self.values.pop().ok_or_else(|| underflow.to_string())?;
        self.bytes = self.bytes.saturating_sub(value_size(&value));
        Ok(value)
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Borrow the top value without changing stack depth or memory accounting.
    pub fn last(&self) -> Option<&Value> {
        self.values.last()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// Per-execution instruction budget shared by QVM hosts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionBudget {
    steps: usize,
    max_steps: usize,
}

impl ExecutionBudget {
    pub fn new(max_steps: usize) -> Self {
        Self {
            steps: 0,
            max_steps,
        }
    }

    /// Account for one instruction and reject execution beyond the configured limit.
    pub fn tick(&mut self) -> Result<(), String> {
        self.steps = self.steps.saturating_add(1);
        if self.steps > self.max_steps {
            return Err(format!(
                "execution exceeded safety limit ({} instructions)",
                self.max_steps
            ));
        }
        Ok(())
    }

    pub fn steps(&self) -> usize {
        self.steps
    }
}

/// Saved caller state for a function invocation.
///
/// The active function's locals live in the VM's current environment; this frame
/// preserves only the caller's locals and the instruction to resume after return.
#[derive(Debug, Clone, PartialEq)]
pub struct CallFrame {
    pub return_pc: usize,
    pub caller_vars: HashMap<String, Value>,
}

/// Push a call frame without allowing the VM's configured call-depth limit to be exceeded.
pub fn push_call_frame(
    frames: &mut Vec<CallFrame>,
    return_pc: usize,
    caller_vars: HashMap<String, Value>,
    max_depth: usize,
) -> Result<(), String> {
    if frames.len() >= max_depth {
        return Err(format!(
            "maximum function call depth exceeded ({max_depth})"
        ));
    }
    frames.push(CallFrame {
        return_pc,
        caller_vars,
    });
    Ok(())
}

/// Restore the saved caller frame, reporting a language-level error on stray returns.
pub fn pop_call_frame(frames: &mut Vec<CallFrame>) -> Result<CallFrame, String> {
    frames
        .pop()
        .ok_or_else(|| "return used outside a function call".to_string())
}

/// Bounded function-call stack owned by the reusable QVM runtime.
#[derive(Debug, Default)]
pub struct CallStack {
    frames: Vec<CallFrame>,
}

impl CallStack {
    /// Save the caller and enforce the configured maximum nesting depth.
    pub fn push(&mut self, return_pc: usize, caller_vars: HashMap<String, Value>, max_depth: usize) -> Result<(), String> {
        push_call_frame(&mut self.frames, return_pc, caller_vars, max_depth)
    }
    /// Restore the most recent caller frame.
    pub fn pop(&mut self) -> Result<CallFrame, String> { pop_call_frame(&mut self.frames) }
    pub fn is_empty(&self) -> bool { self.frames.is_empty() }
    pub fn len(&self) -> usize { self.frames.len() }
}

/// Resolve a variable using QORVYNT's local-before-global lookup rule.
pub fn load_variable<'a>(
    locals: &'a HashMap<String, Value>,
    globals: &'a HashMap<String, Value>,
    name: &str,
) -> Option<&'a Value> {
    locals.get(name).or_else(|| globals.get(name))
}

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

/// Local/global variable storage with aggregate live-state memory accounting.
#[derive(Debug, Default)]
pub struct VariableEnvironment {
    locals: HashMap<String, Value>,
    globals: HashMap<String, Value>,
    state_bytes: usize,
}

impl VariableEnvironment {
    pub fn load(&self, name: &str) -> Option<&Value> {
        load_variable(&self.locals, &self.globals, name)
    }

    pub fn declare(
        &mut self,
        name: String,
        value: Value,
        global_scope: bool,
    ) -> Result<(), String> {
        let bindings = if global_scope {
            &mut self.globals
        } else {
            &mut self.locals
        };
        let next =
            runtime_state_bytes_after_update(self.state_bytes, &name, bindings.get(&name), &value)?;
        bindings.insert(name, value);
        self.state_bytes = next;
        Ok(())
    }

    pub fn store(&mut self, name: &str, value: Value) -> Result<(), String> {
        if let Some(old) = self.locals.get(name) {
            let next = runtime_state_bytes_after_update(self.state_bytes, name, Some(old), &value)?;
            self.locals.insert(name.to_string(), value);
            self.state_bytes = next;
        } else if let Some(old) = self.globals.get(name) {
            let next = runtime_state_bytes_after_update(self.state_bytes, name, Some(old), &value)?;
            self.globals.insert(name.to_string(), value);
            self.state_bytes = next;
        } else {
            return Err(format!(
                "assignment to undefined variable '{name}'; use 'define' first"
            ));
        }
        Ok(())
    }

    pub fn set_indexed<F>(
        &mut self,
        name: &str,
        index: Value,
        value: Value,
        setter: F,
    ) -> Result<(), String>
    where
        F: FnOnce(&mut Value, Value, Value) -> Result<(), String>,
    {
        let old_size = binding_size(
            name,
            self.load(name)
                .ok_or_else(|| format!("undefined variable '{name}'"))?,
        );
        let collection = if let Some(local) = self.locals.get_mut(name) {
            local
        } else {
            self.globals
                .get_mut(name)
                .ok_or_else(|| format!("undefined variable '{name}'"))?
        };
        setter(collection, index, value)?;
        ensure_value_depth(collection)?;
        self.state_bytes = runtime_state_bytes_after_sizes(
            self.state_bytes,
            old_size,
            binding_size(name, collection),
        )?;
        Ok(())
    }

    pub fn enter_function(
        &mut self,
        params: &[String],
        values: Vec<Value>,
    ) -> Result<HashMap<String, Value>, String> {
        let added = params
            .iter()
            .zip(values.iter())
            .map(|(name, value)| binding_size(name, value))
            .fold(0usize, |total, size| total.saturating_add(size));
        let next = self.state_bytes.saturating_add(added);
        if next > MAX_RUNTIME_STATE_BYTES {
            return Err(format!(
                "live variable/call-frame values exceed safety limit ({MAX_RUNTIME_STATE_BYTES} estimated bytes)"
            ));
        }
        let mut locals = HashMap::new();
        for (name, value) in params.iter().zip(values) {
            locals.insert(name.clone(), value);
        }
        let caller = std::mem::replace(&mut self.locals, locals);
        self.state_bytes = next;
        Ok(caller)
    }

    pub fn restore_caller(&mut self, caller: HashMap<String, Value>) {
        self.state_bytes = self
            .state_bytes
            .saturating_sub(binding_map_size(&self.locals));
        self.locals = caller;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Value;
    use std::collections::BTreeMap;

    #[test]
    fn variable_environment_tracks_scope_assignment_and_frames() {
        let mut env = VariableEnvironment::default();
        env.declare("shared".into(), Value::Int(10), true).unwrap();
        assert_eq!(env.load("shared"), Some(&Value::Int(10)));
        env.declare("shared".into(), Value::Int(20), false).unwrap();
        assert_eq!(env.load("shared"), Some(&Value::Int(20)));
        env.store("shared", Value::Int(30)).unwrap();
        assert_eq!(env.load("shared"), Some(&Value::Int(30)));
        assert!(env
            .store("missing", Value::Int(1))
            .unwrap_err()
            .contains("undefined variable"));

        let caller = env
            .enter_function(&["arg".into()], vec![Value::Int(7)])
            .unwrap();
        assert_eq!(env.load("arg"), Some(&Value::Int(7)));
        assert_eq!(env.load("shared"), Some(&Value::Int(10)));
        env.declare("inside".into(), Value::Bool(true), false)
            .unwrap();
        env.restore_caller(caller);
        assert_eq!(env.load("shared"), Some(&Value::Int(30)));
        assert_eq!(env.load("arg"), None);
        assert_eq!(env.load("inside"), None);
    }

    #[test]
    fn variable_environment_updates_indexed_values_and_budget() {
        let mut env = VariableEnvironment::default();
        env.declare("items".into(), Value::Array(vec![Value::Int(1)]), true)
            .unwrap();
        let before = env.state_bytes;
        env.set_indexed(
            "items",
            Value::Int(0),
            Value::Int(2),
            |collection, index, value| {
                let (Value::Array(items), Value::Int(index)) = (collection, index) else {
                    return Err("invalid test index".into());
                };
                items[index as usize] = value;
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(env.load("items"), Some(&Value::Array(vec![Value::Int(2)])));
        assert_eq!(env.state_bytes, before);
    }

    #[test]
    fn call_stack_owns_depth_limit_and_frame_restoration() {
        let mut stack = CallStack::default();
        let mut caller = HashMap::new();
        caller.insert("x".to_string(), Value::Int(9));
        stack.push(17, caller.clone(), 1).unwrap();
        assert_eq!(stack.len(), 1);
        assert!(stack.push(18, HashMap::new(), 1).is_err());
        let frame = stack.pop().unwrap();
        assert_eq!(frame.return_pc, 17);
        assert_eq!(frame.caller_vars, caller);
        assert!(stack.is_empty());
        assert!(stack.pop().unwrap_err().contains("outside a function"));
    }

    #[test]
    fn variable_lookup_prefers_locals_then_falls_back_to_globals() {
        let mut locals = HashMap::new();
        let mut globals = HashMap::new();
        globals.insert("shared".to_string(), Value::Int(1));
        globals.insert("global_only".to_string(), Value::Int(2));
        locals.insert("shared".to_string(), Value::Int(3));

        assert_eq!(
            load_variable(&locals, &globals, "shared"),
            Some(&Value::Int(3))
        );
        assert_eq!(
            load_variable(&locals, &globals, "global_only"),
            Some(&Value::Int(2))
        );
        assert_eq!(load_variable(&locals, &globals, "missing"), None);
    }

    #[test]
    fn execution_budget_allows_limit_and_rejects_next_instruction() {
        let mut budget = ExecutionBudget::new(2);
        budget.tick().unwrap();
        budget.tick().unwrap();
        assert_eq!(budget.steps(), 2);
        assert!(budget.tick().unwrap_err().contains("2 instructions"));
        assert_eq!(budget.steps(), 3);
    }

    #[test]
    fn call_frames_enforce_depth_and_restore_caller_state() {
        let mut frames = Vec::new();
        let mut caller = HashMap::new();
        caller.insert("x".to_string(), Value::Int(7));
        push_call_frame(&mut frames, 12, caller.clone(), 1).unwrap();
        assert!(push_call_frame(&mut frames, 13, HashMap::new(), 1)
            .unwrap_err()
            .contains("maximum function call depth"));
        let restored = pop_call_frame(&mut frames).unwrap();
        assert_eq!(restored.return_pc, 12);
        assert_eq!(restored.caller_vars, caller);
        assert!(pop_call_frame(&mut frames)
            .unwrap_err()
            .contains("outside a function"));
    }

    #[test]
    fn operand_stack_rejects_too_many_values() {
        let mut stack = OperandStack::default();
        for _ in 0..MAX_STACK_VALUES {
            stack.push(Value::Int(1)).unwrap();
        }
        let error = stack.push(Value::Int(2)).unwrap_err();
        assert!(
            error.contains("operand stack exceeds safety limit"),
            "{error}"
        );
        assert_eq!(stack.len(), MAX_STACK_VALUES);
    }

    #[test]
    fn operand_stack_owns_accounting_and_underflow() {
        let mut stack = OperandStack::default();
        let value = Value::Array(vec![Value::Int(3), Value::Str("qv".into())]);
        let expected_bytes = value_size(&value);
        stack.push(value).unwrap();
        assert_eq!(stack.len(), 1);
        assert_eq!(stack.bytes, expected_bytes);
        assert!(matches!(stack.pop("empty").unwrap(), Value::Array(_)));
        assert!(stack.is_empty());
        assert_eq!(stack.bytes, 0);
        assert_eq!(stack.pop("empty").unwrap_err(), "empty");
        assert_eq!(stack.bytes, 0);
    }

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
