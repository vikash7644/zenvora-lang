use qorvynt_qvm_core::{decode_program, encode_program, verify, Instruction, Program, Value, Vm};

#[test]
fn false_and_skips_the_right_hand_side_and_preserves_false() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Bool(false)),
        Instruction::JumpIfFalseKeep(6),
        Instruction::Constant(Value::Int(1)),
        Instruction::Constant(Value::Int(0)),
        Instruction::Divide,
        Instruction::And,
        Instruction::Print,
        Instruction::Halt,
    ]);
    let verified = verify(program).expect("short-circuit CFG should verify");
    let execution = Vm::default()
        .execute(&verified)
        .expect("RHS must be skipped");
    assert_eq!(execution.output, vec!["false".to_string()]);
}

#[test]
fn true_or_skips_the_right_hand_side_and_preserves_true() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Bool(true)),
        Instruction::JumpIfTrueKeep(6),
        Instruction::Constant(Value::Int(1)),
        Instruction::Constant(Value::Int(0)),
        Instruction::Divide,
        Instruction::Or,
        Instruction::Print,
        Instruction::Halt,
    ]);
    let verified = verify(program).expect("short-circuit CFG should verify");
    let execution = Vm::default()
        .execute(&verified)
        .expect("RHS must be skipped");
    assert_eq!(execution.output, vec!["true".to_string()]);
}

#[test]
fn short_circuit_instructions_round_trip_through_qvm_artifacts() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Bool(false)),
        Instruction::JumpIfFalseKeep(4),
        Instruction::Constant(Value::Bool(true)),
        Instruction::And,
        Instruction::Print,
        Instruction::Halt,
    ]);
    let encoded = encode_program(&program).expect("encode should succeed");
    let decoded = decode_program(&encoded).expect("decode should succeed");
    assert_eq!(decoded, program);
}

#[test]
fn short_circuit_branches_reject_non_boolean_values() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Int(1)),
        Instruction::JumpIfFalseKeep(2),
        Instruction::Print,
        Instruction::Halt,
    ]);
    let verified = verify(program).expect("structural verification should succeed");
    assert!(Vm::default().execute(&verified).is_err());
}
