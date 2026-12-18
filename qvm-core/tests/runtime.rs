use qorvynt_qvm_core::{verify, Instruction as I, Program, Value, Vm};

#[test]
fn executes_arithmetic_and_prints_result() {
    let p = Program::new(vec![
        I::Constant(Value::Int(20)),
        I::Constant(Value::Int(22)),
        I::Add,
        I::Print,
        I::Halt,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["42"]);
    assert_eq!(result.steps, 5);
}
#[test]
fn rejects_static_stack_underflow() {
    let p = Program::new(vec![I::Add, I::Halt]);
    assert!(verify(p).is_err());
}
#[test]
fn catches_integer_overflow() {
    let p = Program::new(vec![
        I::Constant(Value::Int(i64::MAX)),
        I::Constant(Value::Int(1)),
        I::Add,
        I::Halt,
    ]);
    assert!(Vm::default().execute(&verify(p).unwrap()).is_err());
}
#[test]
fn enforces_gas_and_step_limits() {
    let mut limits = qorvynt_qvm_core::Limits::default();
    limits.max_gas = 1;
    let p = Program::new(vec![I::Constant(Value::Int(1)), I::Print, I::Halt]);
    assert!(Vm::new(limits).execute(&verify(p).unwrap()).is_err());
}
#[test]
fn variables_are_scoped_to_execution() {
    let p = Program::new(vec![
        I::Constant(Value::Int(7)),
        I::Declare("answer".into()),
        I::Load("answer".into()),
        I::Print,
        I::Halt,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.variables.get("answer"), Some(&Value::Int(7)));
    assert_eq!(result.output, vec!["7"]);
}

#[test]
fn rejects_jump_targets_past_program_end() {
    let p = Program::new(vec![I::Jump(3), I::Halt]);
    assert!(verify(p).is_err());
}

#[test]
fn permits_jump_to_program_end_as_exit() {
    let p = Program::new(vec![I::Jump(1)]);
    let verified = verify(p).unwrap();
    let result = Vm::default().execute(&verified).unwrap();
    assert!(result.output.is_empty());
}

#[test]
fn division_by_zero_returns_runtime_error() {
    let p = Program::new(vec![
        I::Constant(Value::Int(9)),
        I::Constant(Value::Int(0)),
        I::Divide,
        I::Halt,
    ]);
    assert!(Vm::default().execute(&verify(p).unwrap()).is_err());
}

#[test]
fn updates_declared_variable() {
    let p = Program::new(vec![
        I::Constant(Value::Int(1)),
        I::Declare("counter".into()),
        I::Constant(Value::Int(2)),
        I::Store("counter".into()),
        I::Load("counter".into()),
        I::Print,
        I::Halt,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["2"]);
    assert_eq!(result.variables.get("counter"), Some(&Value::Int(2)));
}

#[test]
fn binary_artifact_round_trips_nested_values_and_execution() {
    use std::collections::BTreeMap;
    let mut map = BTreeMap::new();
    map.insert("label".to_string(), Value::String("QORVYNT".to_string()));
    map.insert("ready".to_string(), Value::Bool(true));
    let program = Program::new(vec![I::Constant(Value::Map(map)), I::Print, I::Halt]);
    let artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    let decoded = qorvynt_qvm_core::decode_program(&artifact).unwrap();
    assert_eq!(decoded, program);
    let result = Vm::default().execute(&verify(decoded).unwrap()).unwrap();
    assert_eq!(result.output.len(), 1);
}

#[test]
fn binary_artifact_rejects_truncation_and_trailing_data() {
    let program = Program::new(vec![I::Constant(Value::Int(42)), I::Print, I::Halt]);
    let mut artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    let truncated = artifact[..artifact.len() - 1].to_vec();
    assert!(qorvynt_qvm_core::decode_program(&truncated).is_err());
    artifact.push(0);
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
}

#[test]
fn binary_artifact_rejects_unknown_version_and_opcode() {
    let program = Program::new(vec![I::Constant(Value::Int(1)), I::Halt]);
    let mut artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    artifact[4] = 99;
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
    let mut artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    artifact[14] = 255;
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
}

#[test]
fn binary_artifact_encodes_named_set_index_instruction() {
    let program = Program::new(vec![
        I::Constant(Value::Array(vec![Value::Int(1)])),
        I::Declare("items".into()),
        I::Constant(Value::Int(0)),
        I::Constant(Value::Int(2)),
        I::SetIndex("items".into()),
        I::Halt,
    ]);
    let encoded = qorvynt_qvm_core::encode_program(&program).unwrap();
    let decoded = qorvynt_qvm_core::decode_program(&encoded).unwrap();
    assert_eq!(decoded.instructions, program.instructions);
}

#[test]
fn binary_artifact_encoding_is_deterministic() {
    let program = Program::new(vec![I::Constant(Value::Int(123)), I::Print, I::Halt]);
    let first = qorvynt_qvm_core::encode_program(&program).unwrap();
    let second = qorvynt_qvm_core::encode_program(&program).unwrap();
    assert_eq!(first, second);
}

#[test]
fn binary_artifact_rejects_counts_impossible_for_remaining_bytes() {
    // Header: magic, version, entry=0, instruction_count=1.
    let mut array = b"QVM\0".to_vec();
    array.extend_from_slice(&1u16.to_le_bytes());
    array.extend_from_slice(&0u32.to_le_bytes());
    array.extend_from_slice(&1u32.to_le_bytes());
    // Constant(Array(count=1,000,000)) with no array payload.
    array.extend_from_slice(&[0, 3]);
    array.extend_from_slice(&1_000_000u32.to_le_bytes());
    assert!(qorvynt_qvm_core::decode_program(&array).is_err());

    // A million instructions cannot fit in this short artifact.
    let mut instructions = b"QVM\0".to_vec();
    instructions.extend_from_slice(&1u16.to_le_bytes());
    instructions.extend_from_slice(&0u32.to_le_bytes());
    instructions.extend_from_slice(&1_000_000u32.to_le_bytes());
    assert!(qorvynt_qvm_core::decode_program(&instructions).is_err());
}

#[test]
fn binary_artifact_rejects_invalid_boolean_encoding() {
    let mut artifact = b"QVM\0".to_vec();
    artifact.extend_from_slice(&1u16.to_le_bytes());
    artifact.extend_from_slice(&0u32.to_le_bytes());
    artifact.extend_from_slice(&2u32.to_le_bytes());
    artifact.extend_from_slice(&[0, 1, 2, 27]); // Constant(Bool(2)), Halt
    assert!(qorvynt_qvm_core::decode_program(&artifact).is_err());
}

#[test]
fn binary_artifact_round_trips_all_value_variants() {
    use std::collections::BTreeMap;

    let mut map = BTreeMap::new();
    map.insert("empty".to_string(), Value::Null);
    map.insert(
        "nested".to_string(),
        Value::Array(vec![
            Value::Int(-7),
            Value::Bool(false),
            Value::String("QORVYNT 🧠".to_string()),
        ]),
    );

    let values = vec![
        Value::Int(i64::MIN),
        Value::Bool(true),
        Value::Bool(false),
        Value::String(String::new()),
        Value::String("line one\\nline two".to_string()),
        Value::Array(vec![]),
        Value::Array(vec![Value::Null, Value::Int(0)]),
        Value::Map(map),
        Value::Null,
    ];
    let mut instructions = Vec::new();
    for value in values {
        instructions.push(I::Constant(value));
        instructions.push(I::Print);
    }
    instructions.push(I::Halt);

    let program = Program::new(instructions);
    let artifact = qorvynt_qvm_core::encode_program(&program).unwrap();
    assert_eq!(
        qorvynt_qvm_core::decode_program(&artifact).unwrap(),
        program
    );
}

#[test]
fn binary_artifact_rejects_invalid_utf8_and_duplicate_map_keys() {
    // Constant(String([0xff])), Halt.
    let mut invalid_utf8 = b"QVM\\0".to_vec();
    invalid_utf8.extend_from_slice(&1u16.to_le_bytes());
    invalid_utf8.extend_from_slice(&0u32.to_le_bytes());
    invalid_utf8.extend_from_slice(&2u32.to_le_bytes());
    invalid_utf8.extend_from_slice(&[0, 2]);
    invalid_utf8.extend_from_slice(&1u32.to_le_bytes());
    invalid_utf8.push(0xff);
    invalid_utf8.push(27);
    assert!(qorvynt_qvm_core::decode_program(&invalid_utf8).is_err());

    // Constant(Map([("x", Null), ("x", Null)])), Halt.
    let mut duplicate_keys = b"QVM\\0".to_vec();
    duplicate_keys.extend_from_slice(&1u16.to_le_bytes());
    duplicate_keys.extend_from_slice(&0u32.to_le_bytes());
    duplicate_keys.extend_from_slice(&2u32.to_le_bytes());
    duplicate_keys.extend_from_slice(&[0, 4]);
    duplicate_keys.extend_from_slice(&2u32.to_le_bytes());
    for _ in 0..2 {
        duplicate_keys.extend_from_slice(&1u32.to_le_bytes());
        duplicate_keys.push(b'x');
        duplicate_keys.extend_from_slice(&[5]);
    }
    duplicate_keys.push(27);
    assert!(qorvynt_qvm_core::decode_program(&duplicate_keys).is_err());
}

#[test]
fn calls_function_with_argument_and_returns_value() {
    let p = Program::new(vec![
        I::Constant(Value::Int(41)),
        I::Call {
            target: 4,
            argument_count: 1,
        },
        I::Print,
        I::Halt,
        I::Argument(0),
        I::Constant(Value::Int(1)),
        I::Add,
        I::Return,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["42"]);
}

#[test]
fn nested_function_calls_restore_the_caller_operand_stack() {
    let p = Program::new(vec![
        I::Constant(Value::Int(40)),
        I::Call {
            target: 5,
            argument_count: 1,
        },
        I::Print,
        I::Halt,
        I::Halt,
        I::Argument(0),
        I::Call {
            target: 10,
            argument_count: 1,
        },
        I::Return,
        I::Halt,
        I::Halt,
        I::Argument(0),
        I::Constant(Value::Int(2)),
        I::Add,
        I::Return,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["42"]);
}

#[test]
fn rejects_return_without_active_call_frame() {
    let p = Program::new(vec![I::Constant(Value::Int(1)), I::Return]);
    // A top-level Return is structurally valid as a terminator but invalid at runtime.
    let error = Vm::default().execute(&verify(p).unwrap()).unwrap_err();
    assert!(matches!(
        error,
        qorvynt_qvm_core::VmError::InvalidProgram(_)
    ));
}

#[test]
fn rejects_calls_beyond_the_configured_call_depth() {
    let p = Program::new(vec![
        I::Call {
            target: 2,
            argument_count: 0,
        },
        I::Halt,
        I::Call {
            target: 2,
            argument_count: 0,
        },
    ]);
    let mut limits = qorvynt_qvm_core::Limits::default();
    limits.max_call_depth = 2;
    let error = Vm::new(limits).execute(&verify(p).unwrap()).unwrap_err();
    assert!(matches!(
        error,
        qorvynt_qvm_core::VmError::ResourceLimit {
            resource: "call depth",
            limit: 2
        }
    ));
}

#[test]
fn call_instructions_round_trip_through_binary_artifacts() {
    let p = Program::new(vec![
        I::Constant(Value::Int(9)),
        I::Call {
            target: 4,
            argument_count: 1,
        },
        I::Print,
        I::Halt,
        I::Argument(0),
        I::Return,
    ]);
    let bytes = qorvynt_qvm_core::encode_program(&p).unwrap();
    let decoded = qorvynt_qvm_core::decode_program(&bytes).unwrap();
    assert_eq!(decoded, p);
    assert_eq!(
        Vm::default()
            .execute(&verify(decoded).unwrap())
            .unwrap()
            .output,
        vec!["9"]
    );
}

#[test]
fn verifier_checks_callee_stack_from_an_empty_activation_stack() {
    let p = Program::new(vec![
        I::Call {
            target: 3,
            argument_count: 0,
        },
        I::Halt,
        I::Halt,
        I::Pop,
        I::Return,
    ]);
    assert!(
        verify(p).is_err(),
        "callee must not inherit caller operand values"
    );
}

#[test]
fn calls_preserve_argument_order_for_multiple_parameters() {
    let p = Program::new(vec![
        I::Constant(Value::Int(10)),
        I::Constant(Value::Int(32)),
        I::Call {
            target: 5,
            argument_count: 2,
        },
        I::Print,
        I::Halt,
        I::Argument(0),
        I::Argument(1),
        I::Add,
        I::Return,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["42"]);
}

#[test]
fn function_local_shadowing_is_removed_when_call_returns() {
    let p = Program::new(vec![
        I::Constant(Value::Int(5)),
        I::Declare("value".into()),
        I::Constant(Value::Int(9)),
        I::Call {
            target: 8,
            argument_count: 1,
        },
        I::Print,
        I::Load("value".into()),
        I::Print,
        I::Halt,
        I::Argument(0),
        I::Declare("value".into()),
        I::Argument(0),
        I::Return,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["9", "5"]);
    assert_eq!(result.variables.get("value"), Some(&Value::Int(5)));
}

#[test]
fn executes_recursive_factorial_with_bounded_call_frames() {
    let p = Program::new(vec![
        I::Constant(Value::Int(5)),
        I::Call {
            target: 4,
            argument_count: 1,
        },
        I::Print,
        I::Halt,
        I::Argument(0),
        I::Constant(Value::Int(1)),
        I::LessEqual,
        I::JumpIfFalse(11),
        I::Constant(Value::Int(1)),
        I::Return,
        I::Halt,
        I::Argument(0),
        I::Argument(0),
        I::Constant(Value::Int(1)),
        I::Subtract,
        I::Call {
            target: 4,
            argument_count: 1,
        },
        I::Multiply,
        I::Return,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["120"]);
}

#[test]
fn executes_void_function_without_leaking_a_stack_value() {
    let p = Program::new(vec![
        I::CallVoid {
            target: 4,
            argument_count: 0,
        },
        I::Constant(Value::Int(42)),
        I::Print,
        I::Halt,
        I::Constant(Value::Int(7)),
        I::Print,
        I::ReturnVoid,
    ]);
    let result = Vm::default().execute(&verify(p).unwrap()).unwrap();
    assert_eq!(result.output, vec!["7", "42"]);
}

#[test]
fn void_call_and_return_round_trip_through_binary_artifacts() {
    let p = Program::new(vec![
        I::CallVoid {
            target: 2,
            argument_count: 0,
        },
        I::Halt,
        I::ReturnVoid,
    ]);
    let bytes = qorvynt_qvm_core::encode_program(&p).unwrap();
    let decoded = qorvynt_qvm_core::decode_program(&bytes).unwrap();
    assert_eq!(decoded, p);
    assert!(Vm::default().execute(&verify(decoded).unwrap()).is_ok());
}

#[test]
fn rejects_value_return_from_void_call() {
    let p = Program::new(vec![
        I::CallVoid {
            target: 2,
            argument_count: 0,
        },
        I::Halt,
        I::Constant(Value::Int(9)),
        I::Return,
    ]);
    let error = Vm::default().execute(&verify(p).unwrap()).unwrap_err();
    assert_eq!(
        error,
        qorvynt_qvm_core::VmError::InvalidProgram(
            "value return used by a call that expects no value".into()
        )
    );
}

#[test]
fn rejects_void_return_from_value_call() {
    let p = Program::new(vec![
        I::Call {
            target: 3,
            argument_count: 0,
        },
        I::Print,
        I::Halt,
        I::ReturnVoid,
    ]);
    let error = Vm::default().execute(&verify(p).unwrap()).unwrap_err();
    assert_eq!(
        error,
        qorvynt_qvm_core::VmError::InvalidProgram(
            "void return used by a call that expects a value".into()
        )
    );
}
