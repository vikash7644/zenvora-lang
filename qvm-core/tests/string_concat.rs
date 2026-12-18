use qorvynt_qvm_core::{verify, Instruction, Limits, Program, Value, Vm, VmError};

fn concat_program(left: &str, right: &str) -> Program {
    Program::new(vec![
        Instruction::Constant(Value::String(left.into())),
        Instruction::Constant(Value::String(right.into())),
        Instruction::Add,
        Instruction::Print,
        Instruction::Halt,
    ])
}

#[test]
fn concatenates_two_strings_in_order() {
    let program = verify(concat_program("QOR", "VYNT")).unwrap();
    let execution = Vm::default().execute(&program).unwrap();
    assert_eq!(execution.output, vec!["QORVYNT"]);
}

#[test]
fn integer_addition_remains_supported() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Int(20)),
        Instruction::Constant(Value::Int(22)),
        Instruction::Add,
        Instruction::Print,
        Instruction::Halt,
    ]);
    let execution = Vm::default().execute(&verify(program).unwrap()).unwrap();
    assert_eq!(execution.output, vec!["42"]);
}

#[test]
fn concatenation_respects_string_byte_limit() {
    let limits = Limits {
        max_string_bytes: 5,
        ..Limits::default()
    };
    let program = verify(concat_program("abc", "def")).unwrap();
    let error = Vm::new(limits).execute(&program).unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "string bytes",
            limit: 5
        }
    ));
}
