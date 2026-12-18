use std::collections::BTreeMap;

use qorvynt_qvm_core::{
    decode_program, encode_program, verify, Instruction, Limits, Program, Value, Vm, VmError,
};

fn run(instructions: Vec<Instruction>) -> Result<qorvynt_qvm_core::Execution, VmError> {
    let verified = verify(Program::new(instructions))?;
    Vm::default().execute(&verified)
}

#[test]
fn mutates_array_element_and_keeps_other_elements() {
    let execution = run(vec![
        Instruction::Constant(Value::Int(10)),
        Instruction::Constant(Value::Int(20)),
        Instruction::Constant(Value::Int(30)),
        Instruction::MakeArray(3),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::Int(1)),
        Instruction::Constant(Value::Int(99)),
        Instruction::SetIndex("items".into()),
        Instruction::Load("items".into()),
        Instruction::Print,
        Instruction::Halt,
    ])
    .unwrap();
    assert_eq!(execution.output, vec!["[10, 99, 30]"]);
    assert_eq!(
        execution.variables.get("items"),
        Some(&Value::Array(vec![
            Value::Int(10),
            Value::Int(99),
            Value::Int(30),
        ]))
    );
}

#[test]
fn inserts_and_updates_map_entries() {
    let mut initial = BTreeMap::new();
    initial.insert("name".to_string(), Value::String("QORVYNT".into()));
    let execution = run(vec![
        Instruction::Constant(Value::Map(initial)),
        Instruction::Declare("profile".into()),
        Instruction::Constant(Value::String("level".into())),
        Instruction::Constant(Value::Int(9)),
        Instruction::SetIndex("profile".into()),
        Instruction::Constant(Value::String("name".into())),
        Instruction::Constant(Value::String("QOR".into())),
        Instruction::SetIndex("profile".into()),
        Instruction::Load("profile".into()),
        Instruction::Print,
        Instruction::Halt,
    ])
    .unwrap();
    assert_eq!(execution.output, vec!["{level: 9, name: QOR}"]);
}

#[test]
fn rejects_array_index_out_of_bounds_without_changing_binding() {
    let error = run(vec![
        Instruction::Constant(Value::Int(1)),
        Instruction::MakeArray(1),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::Int(1)),
        Instruction::Constant(Value::Int(5)),
        Instruction::SetIndex("items".into()),
        Instruction::Halt,
    ])
    .unwrap_err();
    assert!(error.to_string().contains("out of bounds"));
}

#[test]
fn rejects_invalid_index_types() {
    let error = run(vec![
        Instruction::Constant(Value::Int(1)),
        Instruction::MakeArray(1),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::String("zero".into())),
        Instruction::Constant(Value::Int(5)),
        Instruction::SetIndex("items".into()),
        Instruction::Halt,
    ])
    .unwrap_err();
    assert!(matches!(error, VmError::TypeError { .. }));
}

#[test]
fn enforces_map_entry_limit_before_inserting() {
    let mut limits = Limits::default();
    limits.max_array_items = 1;
    let verified = verify(Program::new(vec![
        Instruction::Constant(Value::Map(BTreeMap::new())),
        Instruction::Declare("profile".into()),
        Instruction::Constant(Value::String("one".into())),
        Instruction::Constant(Value::Int(1)),
        Instruction::SetIndex("profile".into()),
        Instruction::Constant(Value::String("two".into())),
        Instruction::Constant(Value::Int(2)),
        Instruction::SetIndex("profile".into()),
        Instruction::Halt,
    ]))
    .unwrap();
    let error = Vm::new(limits).execute(&verified).unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "map entries",
            ..
        }
    ));
}

#[test]
fn enforces_array_item_limit_before_indexed_update() {
    let mut limits = Limits::default();
    limits.max_array_items = 1;
    let verified = verify(Program::new(vec![
        Instruction::Constant(Value::Array(vec![Value::Int(1), Value::Int(2)])),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::Int(0)),
        Instruction::Constant(Value::Int(9)),
        Instruction::SetIndex("items".into()),
        Instruction::Halt,
    ]))
    .unwrap();
    let error = Vm::new(limits).execute(&verified).unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "array items",
            ..
        }
    ));
}

#[test]
fn enforces_updated_map_value_size_limit() {
    let mut limits = Limits::default();
    limits.max_string_bytes = 15;
    let verified = verify(Program::new(vec![
        Instruction::Constant(Value::Map(BTreeMap::new())),
        Instruction::Declare("profile".into()),
        Instruction::Constant(Value::String("long-key".into())),
        Instruction::Constant(Value::Int(1)),
        Instruction::SetIndex("profile".into()),
        Instruction::Halt,
    ]))
    .unwrap();
    let error = Vm::new(limits).execute(&verified).unwrap_err();
    assert!(matches!(
        error,
        VmError::ResourceLimit {
            resource: "value bytes",
            ..
        }
    ));
}

#[test]
fn indexed_assignment_round_trips_through_qvm_artifact_codec() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Int(7)),
        Instruction::MakeArray(1),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::Int(0)),
        Instruction::Constant(Value::Int(42)),
        Instruction::SetIndex("items".into()),
        Instruction::Load("items".into()),
        Instruction::Print,
        Instruction::Halt,
    ]);
    let encoded = encode_program(&program).unwrap();
    let decoded = decode_program(&encoded).unwrap();
    assert_eq!(decoded, program);
    let verified = verify(decoded).unwrap();
    assert_eq!(
        Vm::default().execute(&verified).unwrap().output,
        vec!["[42]"]
    );
}
