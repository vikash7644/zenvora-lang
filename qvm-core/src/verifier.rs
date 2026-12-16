//! Structural verifier for QORVYNT bytecode instruction streams.
//!
//! This module is independent of the source compiler, CLI, filesystem and host
//! runtime. Call it before executing any untrusted instruction sequence.

use std::collections::{HashMap, HashSet};

use crate::Op;

const MAX_BYTECODE_INSTRUCTIONS: usize = 1_000_000;
const MAX_STACK_VALUES: usize = 65_536;

fn valid_identifier(name: &str) -> bool {
    if name.is_empty()
        || !name.chars().enumerate().all(|(index, ch)| {
            ch == '_' || ch.is_ascii_alphanumeric() && (index > 0 || !ch.is_ascii_digit())
        })
    {
        return false;
    }
    // These words are recognized by the lexer or statement parser and cannot
    // safely act as ordinary variable, function, parameter, or state names.
    !matches!(
        name,
        "true"
            | "false"
            | "and"
            | "or"
            | "not"
            | "define"
            | "show"
            | "print"
            | "if"
            | "otherwise"
            | "repeat"
            | "break"
            | "continue"
            | "return"
            | "call"
            | "fn"
            | "use"
            | "contract"
            | "state"
            | "action"
            | "view"
    )
}

fn infer_function_return_kinds(code: &[Op], entries: &[usize]) -> Result<HashSet<usize>, String> {
    // Infer return behavior from control flow, not from the mere presence of a
    // RETURN_VALUE opcode. Dead code after an unconditional return must not change a
    // function's call-site stack effect. Mixed reachable void/value returns are rejected
    // because bytecode v1 has no explicit return-type metadata.
    let mut returns_value: HashSet<usize> = HashSet::new();
    for (index, entry) in entries.iter().copied().enumerate() {
        let end = entries.get(index + 1).copied().unwrap_or(code.len());
        let mut visited = HashSet::new();
        let mut pending = vec![entry];
        let mut saw_void_return = false;
        let mut saw_value_return = false;
        while let Some(pc) = pending.pop() {
            if pc < entry || pc >= end || !visited.insert(pc) {
                continue;
            }
            match &code[pc] {
                Op::Return => saw_void_return = true,
                Op::ReturnValue => saw_value_return = true,
                Op::Jump(target) => {
                    if *target >= entry && *target < end {
                        pending.push(*target);
                    }
                }
                Op::JumpIfFalse(target)
                | Op::JumpIfFalseKeep(target)
                | Op::JumpIfTrueKeep(target) => {
                    if *target >= entry && *target < end {
                        pending.push(*target);
                    }
                    if pc + 1 < end {
                        pending.push(pc + 1);
                    }
                }
                _ => {
                    if pc + 1 < end {
                        pending.push(pc + 1);
                    }
                }
            }
        }
        if saw_void_return && saw_value_return {
            return Err(format!("bytecode verifier: function at entry {entry} has inconsistent reachable return kinds"));
        }
        if saw_value_return {
            returns_value.insert(entry);
        }
    }
    Ok(returns_value)
}

pub fn verify_bytecode(code: &[Op]) -> Result<(), String> {
    if code.is_empty() {
        return Ok(());
    }
    if code.len() > MAX_BYTECODE_INSTRUCTIONS {
        return Err(format!(
            "bytecode instruction count exceeds safety limit ({MAX_BYTECODE_INSTRUCTIONS})"
        ));
    }

    let main_exit = code
        .iter()
        .position(|op| matches!(op, Op::Jump(target) if *target == code.len()))
        .ok_or("bytecode verifier: missing main-program exit jump")?;

    let mut entries: Vec<usize> = code
        .iter()
        .filter_map(|op| {
            if let Op::CallTarget { target, .. } = op {
                Some(*target)
            } else {
                None
            }
        })
        .collect();
    entries.sort_unstable();
    entries.dedup();

    for entry in &entries {
        if *entry == 0 || *entry <= main_exit || *entry >= code.len() {
            return Err(format!(
                "bytecode verifier: invalid function entry point {entry}"
            ));
        }
    }
    let mut function_params: HashMap<usize, Vec<String>> = HashMap::new();
    for (index, op) in code.iter().enumerate() {
        match op {
            Op::CallTarget {
                target,
                params,
                arg_count,
            } => {
                if entries.binary_search(target).is_err() {
                    return Err(format!("bytecode verifier: call at instruction {index} does not target a function entry"));
                }
                if params.len() != *arg_count {
                    return Err(format!("bytecode verifier: function entry {target} declares {} parameter(s), but CALL_TARGET records {arg_count}", params.len()));
                }
                if let Some(previous) = function_params.get(target) {
                    if previous != params {
                        return Err(format!("bytecode verifier: function entry {target} has inconsistent parameter metadata across call sites"));
                    }
                } else {
                    function_params.insert(*target, params.clone());
                }
                let mut seen_params = HashSet::new();
                for name in params {
                    if !valid_identifier(name) {
                        return Err(format!(
                            "bytecode verifier: function entry {target} has invalid parameter name"
                        ));
                    }
                    if !seen_params.insert(name) {
                        return Err(format!(
                            "bytecode verifier: function entry {target} has duplicate parameter"
                        ));
                    }
                }
            }
            Op::Jump(target)
            | Op::JumpIfFalse(target)
            | Op::JumpIfFalseKeep(target)
            | Op::JumpIfTrueKeep(target)
                if *target > code.len() =>
            {
                return Err(format!(
                    "bytecode verifier: jump at instruction {index} has invalid target {target}"
                ))
            }
            _ => {}
        }
    }

    let returns_value = infer_function_return_kinds(code, &entries)?;

    let mut regions: Vec<(usize, usize, bool)> = vec![(0, main_exit + 1, true)];
    for (i, entry) in entries.iter().copied().enumerate() {
        let end = entries.get(i + 1).copied().unwrap_or(code.len());
        regions.push((entry, end, false));
    }

    for (start, end, is_main) in regions {
        if start >= end {
            continue;
        }
        let mut depths: HashMap<usize, usize> = HashMap::new();
        let mut pending = vec![(start, 0usize)];
        while let Some((pc, incoming_depth)) = pending.pop() {
            if pc == end {
                if !is_main {
                    return Err(format!("bytecode verifier: function control flow falls through its region ending at instruction {end}"));
                }
                continue;
            }
            if pc < start || pc > end || pc >= code.len() {
                return Err(format!(
                    "bytecode verifier: control flow escapes region at instruction {pc}"
                ));
            }
            if let Some(previous) = depths.get(&pc) {
                if *previous != incoming_depth {
                    return Err(format!("bytecode verifier: inconsistent stack depth at instruction {pc} ({previous} vs {incoming_depth})"));
                }
                continue;
            }
            depths.insert(pc, incoming_depth);

            let op = &code[pc];
            let (required, delta): (usize, isize) = match op {
                Op::Push(_) | Op::PushString(_) | Op::PushBool(_) | Op::Load(_) => (0, 1),
                Op::Store(_)
                | Op::Declare(_)
                | Op::Print
                | Op::Neg
                | Op::Not
                | Op::ReturnValue
                | Op::JumpIfFalse(_) => (1, -1),
                Op::SetIndex(_) => (2, -2),
                Op::Index => (2, -1),
                Op::Add
                | Op::Sub
                | Op::Mul
                | Op::Div
                | Op::And
                | Op::Or
                | Op::Eq
                | Op::Ne
                | Op::Lt
                | Op::Le
                | Op::Gt
                | Op::Ge => (2, -1),
                Op::JumpIfFalseKeep(_) | Op::JumpIfTrueKeep(_) => (1, 0),
                Op::Jump(_) | Op::Return => (0, 0),
                Op::Builtin(_, count) => (*count, 1 - *count as isize),
                Op::CallTarget {
                    target, arg_count, ..
                } => (
                    *arg_count,
                    -(*arg_count as isize) + if returns_value.contains(target) { 1 } else { 0 },
                ),
                Op::Call(name, _) => {
                    return Err(format!(
                        "bytecode verifier: unresolved call '{name}' at instruction {pc}"
                    ))
                }
            };
            if incoming_depth < required {
                return Err(format!(
                    "bytecode verifier: operand stack underflow at instruction {pc}"
                ));
            }
            let outgoing_depth = if delta < 0 {
                incoming_depth - (-delta) as usize
            } else {
                incoming_depth
                    .checked_add(delta as usize)
                    .ok_or("bytecode verifier: stack depth overflow")?
            };
            if outgoing_depth > MAX_STACK_VALUES {
                return Err(format!(
                    "bytecode verifier: operand stack exceeds safety limit at instruction {pc}"
                ));
            }

            let mut enqueue = |target: usize, depth: usize| -> Result<(), String> {
                if target == code.len() && is_main {
                    return Ok(());
                }
                if target < start || target >= end {
                    return Err(format!("bytecode verifier: jump at instruction {pc} escapes its code region to {target}"));
                }
                pending.push((target, depth));
                Ok(())
            };
            match op {
                Op::Jump(target) => {
                    if is_main && pc == main_exit && *target == code.len() {
                        if outgoing_depth != 0 {
                            return Err(format!("bytecode verifier: main program exits with {outgoing_depth} value(s) left on the operand stack"));
                        }
                        continue;
                    }
                    enqueue(*target, outgoing_depth)?;
                }
                Op::JumpIfFalse(target)
                | Op::JumpIfFalseKeep(target)
                | Op::JumpIfTrueKeep(target) => {
                    enqueue(*target, outgoing_depth)?;
                    if pc + 1 < end {
                        pending.push((pc + 1, outgoing_depth));
                    } else if !is_main {
                        return Err(format!(
                            "bytecode verifier: function falls through at instruction {pc}"
                        ));
                    }
                }
                Op::Return | Op::ReturnValue => {
                    if is_main {
                        return Err(format!(
                            "bytecode verifier: return instruction outside a function at {pc}"
                        ));
                    }
                    let expected_depth = if matches!(op, Op::ReturnValue) { 1 } else { 0 };
                    if incoming_depth != expected_depth {
                        return Err(format!(
                            "bytecode verifier: function return at instruction {pc} has {incoming_depth} operand value(s); expected {expected_depth}"
                        ));
                    }
                }
                Op::CallTarget { .. } => {
                    if pc + 1 < end {
                        pending.push((pc + 1, outgoing_depth));
                    } else if !is_main {
                        return Err(format!(
                            "bytecode verifier: function falls through at instruction {pc}"
                        ));
                    }
                }
                _ => {
                    if pc + 1 < end {
                        pending.push((pc + 1, outgoing_depth));
                    } else if is_main {
                        return Err(format!(
                            "bytecode verifier: main program falls through at instruction {pc}"
                        ));
                    } else {
                        return Err(format!(
                            "bytecode verifier: function falls through at instruction {pc}"
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::verify_bytecode;
    use crate::Op;

    #[test]
    fn accepts_empty_and_minimal_valid_programs() {
        assert!(verify_bytecode(&[]).is_ok());
        let code = [Op::Push(42), Op::Print, Op::Jump(3)];
        assert!(verify_bytecode(&code).is_ok());
    }

    #[test]
    fn rejects_stack_underflow_before_execution() {
        let code = [Op::Print, Op::Jump(2)];
        let error = verify_bytecode(&code).unwrap_err();
        assert!(error.contains("operand stack underflow"));
    }

    #[test]
    fn rejects_out_of_range_jump_targets() {
        let code = [Op::Jump(99), Op::Jump(2)];
        let error = verify_bytecode(&code).unwrap_err();
        assert!(error.contains("invalid target"));
    }
    #[test]
    fn rejects_invalid_function_parameter_metadata() {
        let code = [
            Op::CallTarget {
                target: 2,
                params: vec!["bad-name".to_string()],
                arg_count: 1,
            },
            Op::Jump(3),
            Op::Return,
        ];
        let error = verify_bytecode(&code).unwrap_err();
        assert!(error.contains("invalid parameter name"));
    }

    #[test]
    fn rejects_mixed_reachable_function_return_kinds() {
        let code = [
            Op::CallTarget {
                target: 2,
                params: Vec::new(),
                arg_count: 0,
            },
            Op::Jump(7),
            Op::PushBool(true),
            Op::JumpIfFalse(5),
            Op::Return,
            Op::Push(1),
            Op::ReturnValue,
        ];
        let error = verify_bytecode(&code).unwrap_err();
        assert!(error.contains("inconsistent reachable return kinds"));
    }

}
