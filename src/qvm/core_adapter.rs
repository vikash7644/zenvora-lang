//! Compatibility bridge from the legacy bytecode instruction enum to the standalone QVM core.
//! Unsupported instructions remain on the legacy executor until their semantics are ported.
use super::Op;
use super::qvm_core::{verify, Instruction, Program, Value, Vm};

pub(super) fn execute(code: &[Op]) -> Result<Option<Vec<String>>, String> {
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
            Op::JumpIfFalseKeep(target) => Instruction::JumpIfFalseKeep(*target),
            Op::JumpIfTrueKeep(target) => Instruction::JumpIfTrueKeep(*target),
            Op::Jump(target) => Instruction::Jump(*target),
            Op::SetIndex(_) | Op::Call(_, _) | Op::Builtin(_, _)
            | Op::CallTarget { .. } | Op::Return | Op::ReturnValue => return Ok(None),
        };
        instructions.push(instruction);
    }
    instructions.push(Instruction::Halt);
    let program = Program::new(instructions);
    let verified = match verify(program) {
        Ok(program) => program,
        Err(_) => return Ok(None),
    };
    let execution = Vm::default().execute(&verified)
        .map_err(|error| format!("QVM core execution failed: {error}"))?;
    Ok(Some(execution.output))
}

#[cfg(test)]
mod tests {
    use super::execute;
    use crate::qvm::Op;

    #[test]
    fn executes_supported_integer_programs_in_standalone_core() {
        assert_eq!(execute(&[Op::Push(20), Op::Push(22), Op::Add, Op::Print]).unwrap(),
            Some(vec!["42".to_string()]));
    }
    #[test]
    fn executes_string_concatenation_in_standalone_core() {
        let code = [Op::PushString("qor".into()), Op::PushString("vynt".into()), Op::Add, Op::Print];
        assert_eq!(execute(&code).unwrap(), Some(vec!["qorvynt".to_string()]));
    }
    #[test]
    fn executes_short_circuit_and_without_evaluating_rhs() {
        let code = [Op::PushBool(false), Op::JumpIfFalseKeep(4), Op::Push(1),
            Op::Push(0), Op::Div, Op::And, Op::Print];
        // Target skips the invalid RHS and the combining opcode.
        let code = [Op::PushBool(false), Op::JumpIfFalseKeep(6), Op::Push(1),
            Op::Push(0), Op::Div, Op::And, Op::Print];
        assert_eq!(execute(&code).unwrap(), Some(vec!["false".to_string()]));
    }
    #[test]
    fn executes_short_circuit_or_without_evaluating_rhs() {
        let code = [Op::PushBool(true), Op::JumpIfTrueKeep(6), Op::Push(1),
            Op::Push(0), Op::Div, Op::Or, Op::Print];
        assert_eq!(execute(&code).unwrap(), Some(vec!["true".to_string()]));
    }
    #[test]
    fn leaves_builtin_programs_on_legacy_executor() {
        assert_eq!(execute(&[Op::Push(1), Op::Builtin("len".into(), 1), Op::Print]).unwrap(), None);
    }
    #[test]
    fn reports_checked_runtime_errors_from_core() {
        assert!(execute(&[Op::Push(9), Op::Push(0), Op::Div, Op::Print]).is_err());
    }
}
