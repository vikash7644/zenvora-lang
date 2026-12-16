use qorvynt_qvm_core::{verify, Instruction, Program, Value, VmError};

fn program(instructions: Vec<Instruction>) -> Program {
    Program::new(instructions)
}

#[test]
fn accepts_equal_stack_depths_at_branch_merge() {
    let verified = verify(program(vec![
        Instruction::Constant(Value::Bool(true)),
        Instruction::JumpIfFalse(4),
        Instruction::Constant(Value::Int(10)),
        Instruction::Jump(5),
        Instruction::Constant(Value::Int(20)),
        Instruction::Halt,
    ]))
    .expect("both branches reach the merge with one value");
    assert_eq!(verified.max_stack(), 1);
}

#[test]
fn rejects_incompatible_stack_depths_at_branch_merge() {
    let error = verify(program(vec![
        Instruction::Constant(Value::Bool(true)),
        Instruction::JumpIfFalse(5),
        Instruction::Constant(Value::Int(10)),
        Instruction::Jump(5),
        Instruction::Halt,
        Instruction::Halt,
    ]))
    .expect_err("branch paths reach instruction 5 with different depths");
    assert!(
        matches!(error, VmError::InvalidProgram(message) if message.contains("incompatible stack depths"))
    );
}

#[test]
fn rejects_underflow_on_a_reachable_branch() {
    let error = verify(program(vec![
        Instruction::Constant(Value::Bool(true)),
        Instruction::JumpIfFalse(3),
        Instruction::Pop,
        Instruction::Halt,
    ]))
    .expect_err("the fallthrough path pops an empty stack");
    assert!(matches!(
        error,
        VmError::InvalidProgram(message) if message.contains("underflow")
    ));
}

#[test]
fn accepts_a_stack_neutral_infinite_loop() {
    let verified = verify(program(vec![Instruction::Jump(0)]))
        .expect("a loop with a stable stack state is structurally valid");
    assert_eq!(verified.max_stack(), 0);
}

#[test]
fn validates_jump_targets_even_in_unreachable_code() {
    let error = verify(program(vec![Instruction::Halt, Instruction::Jump(99)]))
        .expect_err("invalid jump operands are rejected even in dead code");
    assert!(matches!(
        error,
        VmError::InvalidJump {
            target: 99,
            length: 2
        }
    ));
}

#[test]
fn allows_a_conditional_branch_to_program_exit() {
    verify(program(vec![
        Instruction::Constant(Value::Bool(false)),
        Instruction::JumpIfFalse(2),
    ]))
    .expect("the end of the instruction stream is a valid exit target");
}

#[test]
fn max_stack_includes_operands_before_a_consuming_instruction() {
    let verified = verify(program(vec![
        Instruction::Constant(Value::Int(1)),
        Instruction::Constant(Value::Int(2)),
        Instruction::Add,
        Instruction::Halt,
    ]))
    .expect("valid binary expression");
    assert_eq!(verified.max_stack(), 2);
}
