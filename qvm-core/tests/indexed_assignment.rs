use qorvynt_qvm_core::{
    decode_program, encode_program, verify, Instruction, Program, Value, Vm,
};
use std::collections::BTreeMap;

#[test]
fn updates_array_element_and_reads_it_back() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Array(vec![Value::Int(10), Value::Int(20)])),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::Int(1)),
        Instruction::Constant(Value::Int(42)),
        Instruction::SetIndex("items".into()),
        Instruction::Load("items".into()),
        Instruction::Print,
    ]);
    let result = Vm::default()
        .execute(&verify(program).unwrap())
        .unwrap();
    assert_eq!(result.output, vec!["[10, 42]"]);
}

#[test]
fn inserts_and_updates_map_entries() {
    let mut initial = BTreeMap::new();
    initial.insert("name".to_string(), Value::String("QORVYNT".into()));
    let program = Program::new(vec![
        Instruction::Constant(Value::Map(initial)),
        Instruction::Declare("profile".into()),
        Instruction::Constant(Value::String("name".into())),
        Instruction::Constant(Value::String("QVM".into())),
        Instruction::SetIndex("profile".into()),
        Instruction::Constant(Value::String("level".into())),
        Instruction::Constant(Value::Int(9)),
        Instruction::SetIndex("profile".into()),
        Instruction::Load("profile".into()),
        Instruction::Print,
    ]);
    let result = Vm::default()
        .execute(&verify(program).unwrap())
        .unwrap();
    assert_eq!(result.output, vec!["{level: 9, name: QVM}"]);
}

#[test]
fn rejects_invalid_array_index_and_missing_variable() {
    let out_of_bounds = Program::new(vec![
        Instruction::Constant(Value::Array(vec![Value::Int(1)])),
        Instruction::Declare("items".into()),
        Instruction::Constant(Value::Int(3)),
        Instruction::Constant(Value::Int(2)),
        Instruction::SetIndex("items".into()),
    ]);
    assert!(Vm::default()
        .execute(&verify(out_of_bounds).unwrap())
        .unwrap_err()
        .to_string()
        .contains("out of bounds"));

    let missing = Program::new(vec![
        Instruction::Constant(Value::Int(0)),
        Instruction::Constant(Value::Int(2)),
        Instruction::SetIndex("missing".into()),
    ]);
    assert!(Vm::default()
        .execute(&verify(missing).unwrap())
        .unwrap_err()
        .to_string()
        .contains("unknown variable"));
}

#[test]
fn bytecode_round_trip_preserves_named_set_index_instruction() {
    let program = Program::new(vec![
        Instruction::Constant(Value::Int(0)),
        Instruction::Constant(Value::Int(7)),
        Instruction::SetIndex("items".into()),
        Instruction::Halt,
    ]);
    let encoded = encode_program(&program).unwrap();
    let decoded = decode_program(&encoded).unwrap();
    assert_eq!(decoded.instructions, program.instructions);
}
