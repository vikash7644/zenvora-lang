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
///
/// Every reachable instruction must receive the same stack depth from all
/// predecessors. This is structural verification, not type verification.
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

    // Validate even unreachable jump operands.
    for instruction in &program.instructions {
        if let Instruction::Jump(target)
        | Instruction::JumpIfFalse(target)
        | Instruction::JumpIfFalseKeep(target)
        | Instruction::JumpIfTrueKeep(target) = instruction
        {
            if *target > len {
                return Err(VmError::InvalidJump {
                    target: *target,
                    length: len,
                });
            }
        }
        if let Instruction::Call { target, .. } | Instruction::CallVoid { target, .. } = instruction
        {
            if *target >= len {
                return Err(VmError::InvalidJump {
                    target: *target,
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
        let mut successor_depths = [depth, depth];
        match instruction {
            Instruction::Halt | Instruction::Return | Instruction::ReturnVoid => {}
            Instruction::Jump(target) => successors[0] = Some(*target),
            Instruction::Call { target, .. } | Instruction::CallVoid { target, .. } => {
                successors[0] = Some(*target);
                successor_depths[0] = 0;
                successors[1] = Some(ip + 1);
            }
            Instruction::JumpIfFalse(target)
            | Instruction::JumpIfFalseKeep(target)
            | Instruction::JumpIfTrueKeep(target) => {
                successors[0] = Some(*target);
                successors[1] = Some(ip + 1);
            }
            _ => successors[0] = Some(ip + 1),
        }

        for (successor, successor_depth) in successors.into_iter().zip(successor_depths) {
            let Some(successor) = successor else { continue };
            // The end of the instruction stream is a valid program exit.
            if successor == len {
                continue;
            }
            match incoming[successor] {
                None => {
                    incoming[successor] = Some(successor_depth);
                    worklist.push_back(successor);
                }
                Some(previous) if previous == successor_depth => {}
                Some(previous) => {
                    return Err(VmError::InvalidProgram(format!(
                        "incompatible stack depths at control-flow merge {successor}:                          {previous} and {successor_depth}"
                    )));
                }
            }
        }
    }

    Ok(VerifiedProgram { program, max_stack })
}

/// Returns (minimum required, values popped, values pushed).
fn stack_effect(instruction: &Instruction) -> (usize, usize, usize) {
    match instruction {
        Instruction::Constant(_) | Instruction::Load(_) | Instruction::Argument(_) => (0, 0, 1),
        Instruction::Declare(_)
        | Instruction::Store(_)
        | Instruction::Pop
        | Instruction::Print
        | Instruction::JumpIfFalse(_) => (1, 1, 0),
        Instruction::JumpIfFalseKeep(_) | Instruction::JumpIfTrueKeep(_) => (1, 0, 0),
        Instruction::Negate | Instruction::Not | Instruction::Length => (1, 1, 1),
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
        | Instruction::Index
        | Instruction::Get
        | Instruction::Contains => (2, 2, 1),
        Instruction::MakeArray(count) => (*count, *count, 1),
        Instruction::MakeMap(count) => (*count, *count, 1),
        Instruction::SetIndex(_) => (2, 2, 0),
        Instruction::Call { argument_count, .. } => (*argument_count, *argument_count, 1),
        Instruction::CallVoid { argument_count, .. } => (*argument_count, *argument_count, 0),
        Instruction::Return => (1, 1, 0),
        Instruction::ReturnVoid => (0, 0, 0),
        Instruction::Jump(_) | Instruction::Halt => (0, 0, 0),
    }
}
