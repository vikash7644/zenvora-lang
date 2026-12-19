//! Compatibility bridge from legacy compiler bytecode into the standalone QVM core.
//!
//! Value-returning and void functions are lowered when compiler-emitted call
//! metadata and return instructions agree. Mixed-return functions and
//! legacy-only instructions remain on the reference executor.

use std::collections::BTreeMap;

use super::Op;
use super::qvm_core::{verify, Instruction, Program, Value, Vm};

pub(super) fn execute(code: &[Op]) -> Result<Option<Vec<String>>, String> {
    let mut function_params = BTreeMap::<usize, Vec<String>>::new();
    for op in code {
        if let Op::CallTarget { target, params, arg_count } = op {
            if *arg_count != params.len() {
                return Err("invalid function call argument count".into());
            }
            if let Some(existing) = function_params.insert(*target, params.clone()) {
                if existing != *params {
                    return Err("conflicting parameter metadata for function entry".into());
                }
            }
        }
    }

    // Infer each function's return kind from compiler-emitted exits. Mixed
    // value/void exits remain on the reference executor because the legacy
    // artifact does not persist an explicit return-kind signature.
    let entries: Vec<usize> = function_params.keys().copied().collect();
    let mut function_returns_value = BTreeMap::<usize, bool>::new();
    for (index, entry) in entries.iter().enumerate() {
        let end = entries.get(index + 1).copied().unwrap_or(code.len());
        let body = &code[*entry..end];
        let has_value_return = body.iter().any(|op| matches!(op, Op::ReturnValue));
        let has_void_return = body.iter().any(|op| matches!(op, Op::Return));
        if has_value_return == has_void_return {
            return Ok(None);
        }
        function_returns_value.insert(*entry, has_value_return);
    }

    // Each function parameter is initialized from the active QVM call frame.
    // Account for these inserted instructions when relocating every old IP.
    let mut ip_map = vec![0usize; code.len() + 1];
    let mut cursor = 0usize;
    for old_ip in 0..=code.len() {
        ip_map[old_ip] = cursor;
        cursor += function_params.get(&old_ip).map_or(0, |params| params.len() * 2);
        if old_ip < code.len() {
            cursor += 1;
        }
    }

    let mut relocated = Vec::with_capacity(cursor + 1);
    for (old_ip, op) in code.iter().enumerate() {
        if let Some(params) = function_params.get(&old_ip) {
            for (index, name) in params.iter().enumerate() {
                relocated.push(Instruction::Argument(index));
                relocated.push(Instruction::Declare(name.clone()));
            }
        }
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
            Op::Builtin(name, count) if name == "array" => Instruction::MakeArray(*count),
            Op::Builtin(name, count) if name == "map" => Instruction::MakeMap(*count),
            Op::Builtin(name, 1) if name == "len" => Instruction::Length,
            Op::Builtin(name, 2) if name == "get" => Instruction::Get,
            Op::Builtin(name, 2) if name == "contains" => Instruction::Contains,
            Op::JumpIfFalse(target) => {
                let Some(target) = ip_map.get(*target).copied() else { return Err("invalid branch target in compiler bytecode".into()); };
                Instruction::JumpIfFalse(target)
            }
            Op::JumpIfFalseKeep(target) => {
                let Some(target) = ip_map.get(*target).copied() else { return Err("invalid branch target in compiler bytecode".into()); };
                Instruction::JumpIfFalseKeep(target)
            }
            Op::JumpIfTrueKeep(target) => {
                let Some(target) = ip_map.get(*target).copied() else { return Err("invalid branch target in compiler bytecode".into()); };
                Instruction::JumpIfTrueKeep(target)
            }
            Op::Jump(target) => {
                let Some(target) = ip_map.get(*target).copied() else { return Err("invalid branch target in compiler bytecode".into()); };
                Instruction::Jump(target)
            }
            Op::CallTarget { target, arg_count, .. } => {
                let Some(relocated_target) = ip_map.get(*target).copied() else { return Err("invalid function target in compiler bytecode".into()); };
                match function_returns_value.get(target) {
                    Some(true) => Instruction::Call { target: relocated_target, argument_count: *arg_count },
                    Some(false) => Instruction::CallVoid { target: relocated_target, argument_count: *arg_count },
                    None => return Ok(None),
                }
            }
            Op::ReturnValue => Instruction::Return,
            Op::SetIndex(name) => Instruction::SetIndex(name.clone()),
            Op::Call(_, _) | Op::Builtin(_, _) => return Ok(None),
            Op::Return => {
                let active_entry = entries.iter().rev().find(|entry| **entry <= old_ip);
                match active_entry.and_then(|entry| function_returns_value.get(entry)) {
                    Some(false) => Instruction::ReturnVoid,
                    Some(true) | None => return Ok(None),
                }
            },
        };
        relocated.push(instruction);
    }
    // The old compiler uses the end-of-stream as a valid branch target.
    relocated.push(Instruction::Halt);
    let program = Program::new(relocated);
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
    fn executes_real_qv_function_source_through_compiler_and_qvm_core() {
        let source = "show add(20, 22)\nfn add(left, right) {\n    return left + right\n}\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn executes_nested_qv_function_calls_through_compiler_and_qvm_core() {
        let source = "show outer(20, 22)\nfn add(left, right) {\n    return left + right\n}\nfn outer(a, b) {\n    return add(a, b)\n}\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn executes_supported_integer_programs_in_standalone_core() {
        let code = vec![Op::Push(20), Op::Push(22), Op::Add, Op::Print];
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn executes_compiled_value_function_with_parameter_binding() {
        let code = vec![
            Op::Push(40),
            Op::Push(2),
            Op::CallTarget {
                target: 5,
                params: vec!["left".into(), "right".into()],
                arg_count: 2,
            },
            Op::Print,
            Op::Jump(9),
            Op::Load("left".into()),
            Op::Load("right".into()),
            Op::Add,
            Op::ReturnValue,
        ];
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn relocates_conditional_branches_and_function_parameter_prologues() {
        let code = vec![
            Op::PushBool(false),
            Op::JumpIfFalse(4),
            Op::Push(40),
            Op::Jump(5),
            Op::Push(40),
            Op::Push(2),
            Op::CallTarget {
                target: 9,
                params: vec!["left".into(), "right".into()],
                arg_count: 2,
            },
            Op::Print,
            Op::Jump(13),
            Op::Load("left".into()),
            Op::Load("right".into()),
            Op::Add,
            Op::ReturnValue,
        ];
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn executes_compiled_void_function_through_qvm_core() {
        let source = "call announce()\nfn announce() {\n    show 42\n}\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["42".to_string()]));
    }

    #[test]
    fn lowers_void_function_without_a_value_result() {
        let code = vec![
            Op::CallTarget {
                target: 2,
                params: vec![],
                arg_count: 0,
            },
            Op::Jump(3),
            Op::Return,
        ];
        assert_eq!(execute(&code).unwrap(), Some(vec![]));
    }

    #[test]
    fn executes_len_builtin_for_unicode_strings_arrays_and_maps_in_qvm_core() {
        let source = "show len(\"hé🙂\")\nshow len(array(10, 20, 30))\nshow len(map(\"a\", 1, \"b\", 2))\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(
            execute(&code).unwrap(),
            Some(vec!["3".to_string(), "3".to_string(), "2".to_string()])
        );
    }

    #[test]
    fn executes_get_builtin_for_arrays_and_maps_in_qvm_core() {
        let source = "show get(array(10, 20, 30), 1)\nshow get(map(\"a\", 7, \"b\", 9), \"b\")\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["20".to_string(), "9".to_string()]));
    }

    #[test]
    fn executes_contains_builtin_for_arrays_and_maps_in_qvm_core() {
        let source = "show contains(array(10, 20, 30), 20)\\nshow contains(array(10, 20, 30), 99)\\nshow contains(map(\\\"a\\\", 7, \\\"b\\\", 9), \\\"b\\\")\\nshow contains(map(\\\"a\\\", 7), \\\"missing\\\")\\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["true".to_string(), "false".to_string(), "true".to_string(), "false".to_string()]));
    }

    #[test]
    fn leaves_unsupported_builtin_arities_on_legacy_executor() {
        let code = vec![Op::Push(1), Op::Builtin("len".into(), 2), Op::Print];
        assert_eq!(execute(&code).unwrap(), None);
    }

    #[test]
    fn executes_string_concatenation_in_standalone_core() {
        let code = vec![
            Op::PushString("qor".into()),
            Op::PushString("vynt".into()),
            Op::Add,
            Op::Print,
        ];
        assert_eq!(execute(&code).unwrap(), Some(vec!["qorvynt".to_string()]));
    }

    #[test]
    fn executes_compiled_string_concatenation_through_qvm_core() {
        let source = "show \"QOR\" + \"VYNT\"\n";
        let (code, _layout) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["QORVYNT".to_string()]));
    }

    #[test]
    fn executes_short_circuit_and_without_evaluating_rhs() {
        let code = vec![
            Op::PushBool(false),
            Op::JumpIfFalseKeep(6),
            Op::Push(1),
            Op::Push(0),
            Op::Div,
            Op::And,
            Op::Print,
        ];
        assert_eq!(execute(&code).unwrap(), Some(vec!["false".to_string()]));
    }

    #[test]
    fn executes_short_circuit_or_without_evaluating_rhs() {
        let code = vec![
            Op::PushBool(true),
            Op::JumpIfTrueKeep(6),
            Op::Push(1),
            Op::Push(0),
            Op::Div,
            Op::Or,
            Op::Print,
        ];
        assert_eq!(execute(&code).unwrap(), Some(vec!["true".to_string()]));
    }

    #[test]
    fn executes_compiler_generated_short_circuit_and_through_qvm_core() {
        let source = "show false and (1 / 0 == 0)\n";
        let (code, _) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["false".to_string()]));
    }

    #[test]
    fn executes_compiler_generated_short_circuit_or_through_qvm_core() {
        let source = "show true or (1 / 0 == 0)\n";
        let (code, _) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["true".to_string()]));
    }

    #[test]
    fn evaluates_rhs_for_non_short_circuit_and_and_or() {
        let and_source = "show true and true\n";
        let (and_code, _) = crate::compile_with_layout(and_source).expect("AND source should compile");
        assert_eq!(execute(&and_code).unwrap(), Some(vec!["true".to_string()]));

        let or_source = "show false or true\n";
        let (or_code, _) = crate::compile_with_layout(or_source).expect("OR source should compile");
        assert_eq!(execute(&or_code).unwrap(), Some(vec!["true".to_string()]));
    }

    #[test]
    fn rejects_non_boolean_short_circuit_operands_in_core() {
        let code = vec![
            Op::Push(1),
            Op::JumpIfFalseKeep(2),
            Op::Print,
        ];
        assert!(execute(&code).is_err());
    }

    #[test]
    fn executes_compiler_generated_array_indexed_assignment_through_qvm_core() {
        let source = "define items := array(10, 20, 30)\nitems[1] := 99\nshow items[1]\n";
        let (code, _) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["99".to_string()]));
    }

    #[test]
    fn executes_compiler_generated_array_indexed_assignment_and_preserves_other_items() {
        let source = "define items := array(10, 20, 30)\nitems[1] := 99\nshow items\n";
        let (code, _) = crate::compile_with_layout(source).expect("source should compile");
        assert_eq!(execute(&code).unwrap(), Some(vec!["[10, 99, 30]".to_string()]));
    }

    #[test]
    fn reports_checked_runtime_errors_from_core() {
        let code = vec![Op::Push(9), Op::Push(0), Op::Div, Op::Print];
        assert!(execute(&code).is_err());
    }
}
