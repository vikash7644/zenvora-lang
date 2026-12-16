use qorvynt_qvm_core::{verify, Instruction as I, Limits, Program, Value, Vm, VmError};

#[test]
fn enforces_operand_stack_limit_at_runtime() {
    let mut limits = Limits::default();
    limits.max_stack = 1;
    let program = Program::new(vec![
        I::Constant(Value::Int(1)),
        I::Constant(Value::Int(2)),
        I::Halt,
    ]);
    let error = Vm::new(limits)
        .execute(&verify(program).unwrap())
        .unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "operand stack",
            limit: 1
        }
    ));
}

#[test]
fn enforces_variable_limit() {
    let mut limits = Limits::default();
    limits.max_variables = 1;
    let program = Program::new(vec![
        I::Constant(Value::Int(1)),
        I::Declare("first".into()),
        I::Constant(Value::Int(2)),
        I::Declare("second".into()),
        I::Halt,
    ]);
    let error = Vm::new(limits)
        .execute(&verify(program).unwrap())
        .unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "variable",
            limit: 1
        }
    ));
}

#[test]
fn enforces_array_item_limit() {
    let mut limits = Limits::default();
    limits.max_array_items = 1;
    let program = Program::new(vec![
        I::Constant(Value::Int(1)),
        I::Constant(Value::Int(2)),
        I::MakeArray(2),
        I::Halt,
    ]);
    let error = Vm::new(limits)
        .execute(&verify(program).unwrap())
        .unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "array items",
            limit: 1
        }
    ));
}

#[test]
fn enforces_value_byte_limit() {
    let mut limits = Limits::default();
    limits.max_string_bytes = 3;
    let program = Program::new(vec![
        I::Constant(Value::String("four".into())),
        I::Halt,
    ]);
    let error = Vm::new(limits)
        .execute(&verify(program).unwrap())
        .unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "value bytes",
            limit: 3
        }
    ));
}

#[test]
fn enforces_instruction_step_limit() {
    let mut limits = Limits::default();
    limits.max_steps = 1;
    let program = Program::new(vec![
        I::Constant(Value::Int(42)),
        I::Print,
        I::Halt,
    ]);
    let error = Vm::new(limits)
        .execute(&verify(program).unwrap())
        .unwrap_err();
    assert!(matches!(error, VmError::StepLimit { limit: 1 }));
}

#[test]
fn enforces_gas_limit_independently_of_step_limit() {
    let mut limits = Limits::default();
    limits.max_gas = 1;
    let program = Program::new(vec![
        I::Constant(Value::Int(7)),
        I::Print,
        I::Halt,
    ]);
    let error = Vm::new(limits)
        .execute(&verify(program).unwrap())
        .unwrap_err();
    assert!(matches!(error, VmError::GasExhausted { limit: 1 }));
}
