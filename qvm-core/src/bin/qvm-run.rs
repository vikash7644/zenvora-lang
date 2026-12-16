use std::{env, fs, io::Read, process};

use qorvynt_qvm_core::{decode_program, verify, Vm};

const MAX_ARTIFACT_BYTES: u64 = 16 * 1024 * 1024;

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let path = args.next().ok_or_else(|| {
        "usage: qvm-run <program.qvmb>".to_string()
    })?;
    if args.next().is_some() {
        return Err("usage: qvm-run <program.qvmb>".into());
    }

    let metadata = fs::metadata(&path)
        .map_err(|error| format!("cannot inspect '{path}': {error}"))?;
    if !metadata.is_file() {
        return Err(format!("'{path}' is not a regular file"));
    }
    if metadata.len() > MAX_ARTIFACT_BYTES {
        return Err(format!(
            "artifact exceeds the {} MiB safety limit",
            MAX_ARTIFACT_BYTES / (1024 * 1024)
        ));
    }

    let file = fs::File::open(&path)
        .map_err(|error| format!("cannot read '{path}': {error}"))?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_ARTIFACT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read '{path}': {error}"))?;
    if bytes.len() as u64 > MAX_ARTIFACT_BYTES {
        return Err("artifact exceeds the 16 MiB safety limit".into());
    }

    let program = decode_program(&bytes)
        .map_err(|error| format!("invalid QVM artifact: {error}"))?;
    let verified = verify(program)
        .map_err(|error| format!("program verification failed: {error}"))?;
    let execution = Vm::default()
        .execute(&verified)
        .map_err(|error| format!("QVM execution failed: {error}"))?;

    for line in execution.output {
        println!("{line}");
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("qvm-run: {error}");
        process::exit(1);
    }
}
