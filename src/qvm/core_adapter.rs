//! Compatibility bridge from the legacy bytecode instruction enum to the
//! standalone QVM core. Unsupported or conservatively unverifiable programs
//! remain on the legacy executor until their semantics are ported explicitly.

use super::Op;
use super::qvm_core::{verify, Instruction, Program, Value, Vm};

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

#[cfg(test)]
mod tests {
    use super::execute;
    use crate::qvm::Op;

    #[test]
    fn executes_supported_integer_programs_in_standalone_core() {
        let code = vec![Op::Push(20), Op::Push(22), Op::Add, Op::Print];
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn leaves_builtin_programs_on_legacy_executor() {
        let code = vec![Op::Push(1), Op::Builtin("len".into(), 1), Op::Print];
        assert_eq!(execute(&code).unwrap(), None);
    }

    #[test]
    fn leaves_string_concatenation_on_legacy_executor() {
        let code = vec![
            Op::PushString("qor".into()),
            Op::PushString("vynt".into()),
            Op::Add,
            Op::Print,
        ];
        assert_eq!(execute(&code).unwrap(), None);
    }

    #[test]
    fn reports_checked_runtime_errors_from_core() {
        let code = vec![Op::Push(9), Op::Push(0), Op::Div, Op::Print];
        assert!(execute(&code).is_err());
    }
}
