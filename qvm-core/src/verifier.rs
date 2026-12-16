use super::{
    error::{VmError, VmResult},
    instruction::{Instruction, Program},
};

#[derive(Debug, Clone)]
pub struct VerifiedProgram {
    program: Program,
    max_stack: usize,
}
impl VerifiedProgram {
    pub fn program(&self) -> &Program {
        &self.program
    }
    pub fn max_stack(&self) -> usize {
        self.max_stack
    }
}

/// Performs a conservative structural preflight before instruction execution.
/// This is not a replacement for control-flow-sensitive type verification.
pub fn verify(program: Program) -> VmResult<VerifiedProgram> {
    if program.is_empty() {
        return Err(VmError::InvalidProgram(
            "program has no instructions".into(),
        ));
    }
    if program.entry >= program.len() {
        return Err(VmError::InvalidJump {
            target: program.entry,
            length: program.len(),
        });
    }
    let len = program.len();
    let mut max_stack = 0usize;
    let mut depth = 0usize;
    for (ip, instruction) in program.instructions.iter().enumerate() {
        // Validate all control-flow targets before stack-effect handling.
        match instruction {
            Instruction::Jump(target) | Instruction::JumpIfFalse(target) if *target > len => {
                return Err(VmError::InvalidJump {
                    target: *target,
                    length: len,
                })
            }
            _ => {}
        }
        match instruction {
            Instruction::Constant(_) | Instruction::Load(_) => depth += 1,
            Instruction::Declare(_)
            | Instruction::Store(_)
            | Instruction::Pop
            | Instruction::Print
            | Instruction::JumpIfFalse(_) => {
                if depth < 1 {
                    return Err(VmError::InvalidProgram(format!(
                        "stack underflow is statically possible at instruction {ip}"
                    )));
                }
                depth -= 1;
            }
            Instruction::Negate | Instruction::Not => {
                if depth < 1 {
                    return Err(VmError::InvalidProgram(format!(
                        "unary operation may underflow at instruction {ip}"
                    )));
                }
            }
            Instruction::Duplicate => {
                if depth < 1 {
                    return Err(VmError::InvalidProgram(format!(
                        "duplicate on empty stack at {ip}"
                    )));
                }
                depth += 1;
            }
            Instruction::Add
            | Instruction::Subtract
            | Instruction::Multiply
            | Instruction::Divide
            | Instruction::Remainder
            | Instruction::Equal
            | Instruction::NotEqual
            | Instruction::Less
            | Instruction::LessEqual
            | Instruction::Greater
            | Instruction::GreaterEqual
            | Instruction::And
            | Instruction::Or
            | Instruction::Index => {
                if depth < 2 {
                    return Err(VmError::InvalidProgram(format!(
                        "binary operation may underflow at {ip}"
                    )));
                }
                depth -= 1;
            }
            Instruction::MakeArray(count) => {
                if depth < *count {
                    return Err(VmError::InvalidProgram(format!(
                        "array construction may underflow at {ip}"
                    )));
                }
                depth = depth - count + 1;
            }
            Instruction::SetIndex => {
                if depth < 3 {
                    return Err(VmError::InvalidProgram(format!(
                        "indexed assignment may underflow at {ip}"
                    )));
                }
                depth -= 3;
            }
            Instruction::Jump(_) | Instruction::Halt => {}
        }
        max_stack = max_stack.max(depth);
    }
    Ok(VerifiedProgram { program, max_stack })
}
