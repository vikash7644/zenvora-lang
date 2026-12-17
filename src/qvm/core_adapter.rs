//! Compatibility bridge from the legacy bytecode instruction enum to the standalone QVM core.
//! Unsupported instructions remain on the legacy executor until their semantics are ported.
use super::Op;
use super::qvm_core::{verify, Instruction, Program, Value, Vm};

pub(super) fn execute(code: &[Op]) -> Result<Option<Vec<String>>, String> {
    let mut instructions = Vec::with_capacity(code.len() + 1);
    let mut function_entries: Vec<usize> = code
        .iter()
        .filter_map(|op| {
            if let Op::CallTarget { target, .. } = op {
                Some(*target)
            } else {
                None
            }
        })
        .collect();
    function_entries.sort_unstable();
    function_entries.dedup();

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
            Op::CallTarget {
                target,
                params,
                arg_count,
            } => {
                let end = function_entries
                    .iter()
                    .copied()
                    .find(|entry| *entry > *target)
                    .unwrap_or(code.len());
                let returns_value = code
                    .get(*target..end)
                    .unwrap_or(&[])
                    .iter()
                    .any(|instruction| matches!(instruction, Op::ReturnValue));
                Instruction::Call {
                    target: *target,
                    params: params.clone(),
                    arg_count: *arg_count,
                    returns_value,
                }
            }
            Op::Return => Instruction::Return,
            Op::ReturnValue => Instruction::ReturnValue,
            Op::SetIndex(_) | Op::Call(_, _) | Op::Builtin(_, _) => return Ok(None),
        };
        instructions.push(instruction);
    }

    instructions.push(Instruction::Halt);
    let program = Program::new(instructions);
    let verified = match verify(program) {
        Ok(program) => program,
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
        assert_eq!(
            execute(&[Op::Push(20), Op::Push(22), Op::Add, Op::Print]).unwrap(),
            Some(vec!["42".to_string()])
        );
    }

    #[test]
    fn executes_string_concatenation_in_standalone_core() {
        let code = [
            Op::PushString("qor".into()),
            Op::PushString("vynt".into()),
            Op::Add,
            Op::Print,
        ];
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["qorvynt".to_string()])
        );
    }

    #[test]
    fn executes_short_circuit_and_without_evaluating_rhs() {
        // Target skips the invalid RHS and the combining opcode.
        let code = [
            Op::PushBool(false),
            Op::JumpIfFalseKeep(6),
            Op::Push(1),
            Op::Push(0),
            Op::Div,
            Op::And,
            Op::Print,
        ];
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["false".to_string()])
        );
    }

    #[test]
    fn executes_short_circuit_or_without_evaluating_rhs() {
        let code = [
            Op::PushBool(true),
            Op::JumpIfTrueKeep(6),
            Op::Push(1),
            Op::Push(0),
            Op::Div,
            Op::Or,
            Op::Print,
        ];
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["true".to_string()])
        );
    }

    #[test]
    fn executes_function_calls_and_value_returns_in_standalone_core() {
        let code = [
            Op::Push(41),
            Op::CallTarget {
                target: 4,
                params: vec!["value".into()],
                arg_count: 1,
            },
            Op::Print,
            Op::Jump(8),
            Op::Load("value".into()),
            Op::Push(1),
            Op::Add,
            Op::ReturnValue,
        ];
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["42".to_string()])
        );
    }

    #[test]
    fn executes_void_function_calls_without_leaking_local_variables() {
        let code = [
            Op::Push(9),
            Op::CallTarget {
                target: 5,
                params: vec!["local".into()],
                arg_count: 1,
            },
            Op::Push(42),
            Op::Print,
            Op::Jump(8),
            Op::Load("local".into()),
            Op::Print,
            Op::Return,
        ];
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["9".to_string(), "42".to_string()])
        );
    }

    #[test]
    fn executes_compiler_generated_function_bytecode_in_standalone_core() {
        let source = "show increment(41)\nfn increment(value) {\nreturn value + 1\n}\n";
        let (code, _) = crate::compile_with_layout(source).unwrap();
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["42".to_string()])
        );
    }

    #[test]
    fn leaves_builtin_programs_on_legacy_executor() {
        assert_eq!(
            execute(&[Op::Push(1), Op::Builtin("len".into(), 1), Op::Print]).unwrap(),
            None
        );
    }

    #[test]
    fn reports_checked_runtime_errors_from_core() {
        assert!(execute(&[Op::Push(9), Op::Push(0), Op::Div, Op::Print]).is_err());
    }
}
