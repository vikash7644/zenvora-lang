use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use qorvynt_qvm_core::{encode_program, Instruction, Program, Value};

fn artifact_path() -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("qorvynt-qvm-{}-{nonce}.qvmb", std::process::id()))
}

#[test]
fn standalone_runner_executes_a_valid_artifact() {
    let path = artifact_path();
    let program = Program::new(vec![
        Instruction::Constant(Value::Int(40)),
        Instruction::Constant(Value::Int(2)),
        Instruction::Add,
        Instruction::Print,
        Instruction::Halt,
    ]);
    fs::write(&path, encode_program(&program).unwrap()).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_qvm-run"))
        .arg(&path)
        .output()
        .expect("qvm-run binary should start");
    let _ = fs::remove_file(&path);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "42");
}

#[test]
fn standalone_runner_rejects_invalid_artifacts() {
    let path = artifact_path();
    fs::write(&path, b"not a QVM artifact").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_qvm-run"))
        .arg(&path)
        .output()
        .expect("qvm-run binary should start");
    let _ = fs::remove_file(&path);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid QVM artifact"));
}

#[test]
fn standalone_runner_rejects_oversized_artifacts_before_reading() {
    let path = artifact_path();
    let file = fs::File::create(&path).unwrap();
    file.set_len(16 * 1024 * 1024 + 1).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_qvm-run"))
        .arg(&path)
        .output()
        .expect("qvm-run binary should start");
    let _ = fs::remove_file(&path);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("16 MiB safety limit"));
}
