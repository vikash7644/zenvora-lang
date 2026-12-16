//! Shared, dependency-free data model for the QORVYNT virtual machine.
//!
//! This crate deliberately contains no compiler, parser, host I/O, or execution
//! loop yet. It establishes a reusable type boundary for the next runtime
//! extraction without changing the existing CLI execution semantics.

/// Verified QORVYNT VM instruction representation.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Push(i64), PushString(String), PushBool(bool), Load(String), Store(String), Declare(String), Add, Sub, Mul, Div, Neg, Not, And, Or, Print,
    Eq, Ne, Lt, Le, Gt, Ge, Index, SetIndex(String), JumpIfFalse(usize), JumpIfFalseKeep(usize), JumpIfTrueKeep(usize), Jump(usize), Call(String, usize), Builtin(String, usize), CallTarget { target: usize, params: Vec<String>, arg_count: usize }, Return, ReturnValue,
}

/// Values carried by the QORVYNT VM operand stack and variable environment.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Str(String),
    Bool(bool),
    Array(Vec<Value>),
    Map(std::collections::BTreeMap<String, Value>),
}

/// Host-provided deterministic gas charging boundary for reusable QVM runtimes.
///
/// The VM requests charges; the embedding host owns limits, accounting, and policy.
pub trait GasCharger {
    fn charge(&mut self, amount: u64) -> Result<(), String>;
}

pub mod runtime;
pub use runtime::{binding_map_size, binding_size, check_map_capacity, ensure_value_depth, pop_stack_value, push_stack_value, runtime_state_bytes_after_sizes, runtime_state_bytes_after_update, set_indexed_value, value_depth, value_size, value_to_string, MAX_COLLECTION_ITEMS, MAX_RUNTIME_STATE_BYTES, MAX_VALUE_BYTES, MAX_VALUE_DEPTH, MAX_STACK_VALUE_BYTES};

#[cfg(test)]
mod tests {
    use super::{Op, Value};

    #[test]
    fn opcode_and_nested_runtime_values_are_constructible() {
        let instruction = Op::Call("sum".to_owned(), 2);
        assert_eq!(instruction, Op::Call("sum".to_owned(), 2));

        let value = Value::Map(std::collections::BTreeMap::from([
            ("items".to_owned(), Value::Array(vec![Value::Int(2), Value::Bool(true)])),
        ]));
        assert_eq!(
            value,
            Value::Map(std::collections::BTreeMap::from([
                ("items".to_owned(), Value::Array(vec![Value::Int(2), Value::Bool(true)])),
            ]))
        );
    }
}
