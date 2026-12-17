use std::collections::VecDeque;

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

/// Verifies stack depth over the reachable control-flow graph.
/// Every reachable instruction must receive the same stack depth from all predecessors.
pub fn verify(program: Program) -> VmResult<VerifiedProgram> {
    let len = program.len();
    if len == 0 {
        return Err(VmError::InvalidProgram(
            "program has no instructions".into(),
        ));
    }
    if program.entry >= len {
        return Err(VmError::InvalidJump {
            target: program.entry,
            length: len,
        });
    }
    for instruction in &program.instructions {
        let target = match instruction {
            Instruction::Jump(t)
            | Instruction::JumpIfFalse(t)
            | Instruction::JumpIfFalseKeep(t)
            | Instruction::JumpIfTrueKeep(t) => Some(*t),
            Instruction::Call {
                target,
                params,
                arg_count,
                ..
            } => {
                if target >= &len || params.len() != *arg_count {
                    return Err(VmError::InvalidProgram(
                        "invalid function call target or argument metadata".into(),
                    ));
                }
                None
            }
            _ => None,
        };
        if let Some(target) = target {
            if target > len {
                return Err(VmError::InvalidJump {
                    target,
                    length: len,
                });
            }
        }
    }

    let mut incoming = vec![None; len];
    let mut worklist = VecDeque::new();
    incoming[program.entry] = Some(0usize);
    worklist.push_back(program.entry);
    let mut max_stack = 0usize;

    while let Some(ip) = worklist.pop_front() {
        let mut depth = incoming[ip].expect("queued instructions have an incoming state");
        let instruction = &program.instructions[ip];
        max_stack = max_stack.max(depth);
        let (required, pops, pushes) = stack_effect(instruction);
        if depth < required {
            return Err(VmError::InvalidProgram(format!(
                "reachable stack underflow at instruction {ip}: need {required}, have {depth}"
            )));
        }
        depth = depth - pops + pushes;
        max_stack = max_stack.max(depth);

        let mut successors = [None, None];
        match instruction {
            Instruction::Halt | Instruction::Return | Instruction::ReturnValue => {}
            Instruction::Jump(target) => successors[0] = Some(*target),
            Instruction::JumpIfFalse(target)
            | Instruction::JumpIfFalseKeep(target)
            | Instruction::JumpIfTrueKeep(target) => {
                successors[0] = Some(*target);
                successors[1] = Some(ip + 1);
            }
            _ => successors[0] = Some(ip + 1),
        }

        for successor in successors.into_iter().flatten() {
            if successor == len {
                continue;
            }
            match incoming[successor] {
                None => {
                    incoming[successor] = Some(depth);
                    worklist.push_back(successor);
                }
                Some(previous) if previous == depth => {}
                Some(previous) => {
                    return Err(VmError::InvalidProgram(format!(
                        "incompatible stack depths at control-flow merge {successor}: {previous} and {depth}"
                    )));
                }
            }
        }
    }
    Ok(VerifiedProgram { program, max_stack })
}

fn stack_effect(instruction: &Instruction) -> (usize, usize, usize) {
    match instruction {
        Instruction::Constant(_) | Instruction::Load(_) => (0, 0, 1),
        Instruction::Declare(_)
        | Instruction::Store(_)
        | Instruction::Pop
        | Instruction::Print
        | Instruction::JumpIfFalse(_) => (1, 1, 0),
        Instruction::JumpIfFalseKeep(_) | Instruction::JumpIfTrueKeep(_) => (1, 0, 0),
        Instruction::Negate | Instruction::Not => (1, 0, 0),
        Instruction::Duplicate => (1, 0, 1),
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
        | Instruction::Index => (2, 2, 1),
        Instruction::MakeArray(count) => (*count, *count, 1),
        Instruction::SetIndex => (3, 3, 0),
        Instruction::Call {
            arg_count,
            returns_value,
            ..
        } => (*arg_count, *arg_count, usize::from(*returns_value)),
        Instruction::ReturnValue => (1, 1, 0),
        Instruction::Jump(_) | Instruction::Halt | Instruction::Return => (0, 0, 0),
    }
}
