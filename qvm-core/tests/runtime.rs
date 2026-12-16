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
