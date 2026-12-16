//! Compatibility bridge from the legacy bytecode instruction enum to the
//! standalone QVM core. Unsupported or conservatively unverifiable programs
//! remain on the legacy executor until their semantics are ported explicitly.

use super::Op;
use qorvynt_qvm_core::{verify, Instruction, Program, Value, Vm};

pub(super) fn execute(code: &[Op]) -> Result<Option<Vec<String>>, String> {
    // String addition has legacy concatenation semantics; the standalone core
    // currently implements checked integer addition only.
    if code.iter().any(|op| matches!(op, Op::PushString(_)))
        && code.iter().any(|op| matches!(op, Op::Add))
    {
        return Ok(None);
    }

    let mut instructions = Vec::with_capacity(code.len() + 1);
    for op in code {
        let instruction = match op {
            Op::Push(value) => Instruction::Constant(Value::Int(*value)),
            Op::PushString(value) => Instruction::Constant(Value::String(value.clone())),
            Op::PushBool(value) => Instruction::Constant(Value::Bool(*value)),
            Op::Load(name) => Instruction::Load(name.clone()),
            Op::Store(name) => Instruction::Store(name.clone()),
            Op::Declare(name) => Instruction::Declare(name.clone()),
            Op::Add => Instruction::Add,
            Op::Sub => Instruction::Subtract,
            Op::Mul => Instruction::Multiply,
            Op::Div => Instruction::Divide,
            Op::Neg => Instruction::Negate,
            Op::Not => Instruction::Not,
            Op::And => Instruction::And,
            Op::Or => Instruction::Or,
            Op::Print => Instruction::Print,
            Op::Eq => Instruction::Equal,
            Op::Ne => Instruction::NotEqual,
            Op::Lt => Instruction::Less,
            Op::Le => Instruction::LessEqual,
            Op::Gt => Instruction::Greater,
            Op::Ge => Instruction::GreaterEqual,
            Op::Index => Instruction::Index,
            Op::JumpIfFalse(target) => Instruction::JumpIfFalse(*target),
            Op::Jump(target) => Instruction::Jump(*target),
            // These opcodes have semantics not yet represented by the core.
            Op::SetIndex(_)
            | Op::JumpIfFalseKeep(_)
            | Op::JumpIfTrueKeep(_)
            | Op::Call(_, _)
            | Op::Builtin(_, _)
            | Op::CallTarget { .. }
            | Op::Return
            | Op::ReturnValue => return Ok(None),
        };
        instructions.push(instruction);
    }

    // Legacy bytecode permits branches to the end of the stream. A terminal
    // Halt instruction gives that boundary an explicit instruction address.
    instructions.push(Instruction::Halt);
    let program = Program::new(instructions);
    let verified = match verify(program) {
        Ok(program) => program,
        // The current verifier is deliberately conservative and not CFG-aware.
        // Preserve compatibility by using the established executor when it
        // cannot prove the translated instruction stream safe.
        Err(_) => return Ok(None),
    };

    let execution = Vm::default()
        .execute(&verified)
        .map_err(|error| format!("QVM core execution failed: {error}"))?;
    Ok(Some(execution.output))
}
