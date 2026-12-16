use qorvynt_qvm_core::{verify, Instruction as I, Program, Value, Vm};

#[test]
fn executes_arithmetic_and_prints_result() {
    let p = Program::new(vec![
        I::Constant(Value::Int(20)),
        I::Constant(Value::Int(22)),
        I::Add,
        I::Print,
        I::Halt,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["42"]);
    assert_eq!(result.steps, 5);
}
#[test]
fn rejects_static_stack_underflow() {
    let p = Program::new(vec![I::Add, I::Halt]);
    assert!(verify(p).is_err());
}
#[test]
fn catches_integer_overflow() {
    let p = Program::new(vec![
        I::Constant(Value::Int(i64::MAX)),
        I::Constant(Value::Int(1)),
        I::Add,
        I::Halt,
    ]);
    assert!(Vm::default().execute(&verify(p).unwrap()).is_err());
}
#[test]
fn enforces_gas_and_step_limits() {
    let mut limits = qorvynt_qvm_core::Limits::default();
    limits.max_gas = 1;
    let p = Program::new(vec![I::Constant(Value::Int(1)), I::Print, I::Halt]);
    assert!(Vm::new(limits).execute(&verify(p).unwrap()).is_err());
}
#[test]
fn variables_are_scoped_to_execution() {
    let p = Program::new(vec![
        I::Constant(Value::Int(7)),
        I::Declare("answer".into()),
        I::Load("answer".into()),
        I::Print,
        I::Halt,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.variables.get("answer"), Some(&Value::Int(7)));
    assert_eq!(result.output, vec!["7"]);
}

#[test]
fn rejects_jump_targets_past_program_end() {
    let p = Program::new(vec![I::Jump(3), I::Halt]);
    assert!(verify(p).is_err());
}

#[test]
fn permits_jump_to_program_end_as_exit() {
    let p = Program::new(vec![I::Jump(1)]);
    let verified = verify(p).unwrap();
    let result = Vm::default().execute(&verified).unwrap();
    assert!(result.output.is_empty());
}

#[test]
fn division_by_zero_returns_runtime_error() {
    let p = Program::new(vec![
        I::Constant(Value::Int(9)),
        I::Constant(Value::Int(0)),
        I::Divide,
        I::Halt,
    ]);
    assert!(Vm::default().execute(&verify(p).unwrap()).is_err());
}

#[test]
fn updates_declared_variable() {
    let p = Program::new(vec![
        I::Constant(Value::Int(1)),
        I::Declare("counter".into()),
        I::Constant(Value::Int(2)),
        I::Store("counter".into()),
        I::Load("counter".into()),
        I::Print,
        I::Halt,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["2"]);
    assert_eq!(result.variables.get("counter"), Some(&Value::Int(2)));
}

#[test]
fn binary_artifact_round_trips_nested_values_and_execution() {
    use std::collections::BTreeMap;
    let mut map = BTreeMap::new();
    map.insert("label".to_string(), Value::String("QORVYNT".to_string()));
    map.insert("ready".to_string(), Value::Bool(true));
    let program = Program::new(vec![I::Constant(Value::Map(map)), I::Print, I::Halt]);
    let artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    let decoded = qorvynt_qvm_core::decode_program(&artifact).unwrap();
    assert_eq!(decoded, program);
    let result = Vm::default().execute(&verify(decoded).unwrap()).unwrap();
    assert_eq!(result.output.len(), 1);
}

#[test]
fn binary_artifact_rejects_truncation_and_trailing_data() {
    let program = Program::new(vec![I::Constant(Value::Int(42)), I::Print, I::Halt]);
    let mut artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    let truncated = artifact[..artifact.len() - 1].to_vec();
    assert!(qorvynt_qvm_core::decode_program(&truncated).is_err());
    artifact.push(0);
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
}

#[test]
fn binary_artifact_rejects_unknown_version_and_opcode() {
    let program = Program::new(vec![I::Constant(Value::Int(1)), I::Halt]);
    let mut artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    artifact[4] = 99;
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
    let mut artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    artifact[14] = 255;
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
}


#[test]
fn binary_artifact_rejects_runtime_unsupported_set_index() {
    let program = Program::new(vec![
        I::Constant(Value::Int(1)),
        I::Constant(Value::Int(0)),
        I::Constant(Value::Int(2)),
        I::SetIndex,
        I::Halt,
    ]);
    assert!(qorvynt_qvm_core::encode_program(&program).is_err());
}
