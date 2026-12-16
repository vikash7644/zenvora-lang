//! Reusable, compiler-independent core types for the QORVYNT virtual machine.
//!
//! This crate intentionally contains no source compiler, CLI, filesystem access,
//! host I/O, or execution policy. It is the first extraction boundary for the
//! standalone QVM. The executor and verified artifact loader remain in the
//! reference CLI until their dependencies can be separated safely.

use std::collections::BTreeMap;

mod runtime;
mod verifier;

pub use runtime::{
    binding_map_size, binding_size, ensure_value_depth, load_variable, pop_call_frame,
    pop_stack_value, push_call_frame, push_stack_value, runtime_state_bytes_after_sizes,
    runtime_state_bytes_after_update, value_depth, value_size, value_to_string, CallFrame,
    CallStack, ExecutionBudget, OperandStack, VariableEnvironment, MAX_CALL_DEPTH, MAX_RUNTIME_STATE_BYTES,
    MAX_STACK_VALUES, MAX_STACK_VALUE_BYTES, MAX_VALUE_BYTES, MAX_VALUE_DEPTH,
};
pub use verifier::{infer_function_return_kinds, verify_bytecode};

/// Values carried by the QORVYNT VM operand stack and variable environment.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Str(String),
    Bool(bool),
    Array(Vec<Value>),
    Map(BTreeMap<String, Value>),
}

/// Instruction representation shared by the QORVYNT compiler and VM.
///
/// Jump destinations are instruction indexes. The bytecode verifier must validate
/// every destination before an instruction sequence is executed.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Push(i64),
    PushString(String),
    PushBool(bool),
    Load(String),
    Store(String),
    Declare(String),
    Add,
    Sub,
    Mul,
    Div,
    Neg,
    Not,
    And,
    Or,
    Print,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Index,
    SetIndex(String),
    JumpIfFalse(usize),
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    Jump(usize),
    Call(String, usize),
    Builtin(String, usize),
    CallTarget {
        target: usize,
        params: Vec<String>,
        arg_count: usize,
    },
    Return,
    ReturnValue,
}

#[cfg(test)]
mod tests {
    use super::{Op, Value};
    use std::collections::BTreeMap;

    #[test]
    fn runtime_values_are_cloneable_and_comparable() {
        let mut map = BTreeMap::new();
        map.insert("answer".to_string(), Value::Int(42));
        let value = Value::Map(map);
        assert_eq!(value.clone(), value);
    }

    #[test]
    fn instruction_values_preserve_jump_targets() {
        let instruction = Op::JumpIfFalse(7);
        assert_eq!(instruction, Op::JumpIfFalse(7));
        assert_ne!(instruction, Op::JumpIfFalse(8));
    }
}
