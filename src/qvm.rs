//! QORVYNT Virtual Machine artifact boundary.
//!
//! This module owns QVM artifact compilation, verified loading, and execution.
//! The instruction loop lives in `executor`; shared value-budget and gas helpers
//! are still crate-root dependencies and remain scheduled for the next isolation pass.

mod bytecode;
pub(super) mod executor;
mod value;
pub(crate) use bytecode::Op;
pub(crate) use value::Value;

use super::{deserialize_bytecode_v2, read_bytecode_source, write_bytecode_v2};

/// Compile QORVYNT source into a verified Bytecode v2 QVM artifact.
pub(super) fn compile(source_path: &str, output_path: &str) -> Result<(), String> {
    write_bytecode_v2(source_path, output_path)
}

/// Load only verified Bytecode v2 artifacts for the QVM-specific execution path.
/// Legacy ZENVORA headers remain readable during the migration window.
pub(super) fn load(path: &str) -> Result<Vec<Op>, String> {
    let serialized = read_bytecode_source(path)?;
    if !(serialized.starts_with("QORVYNT_BYTECODE 2\n")
        || serialized.starts_with("ZENVORA_BYTECODE 2\n"))
    {
        return Err("QVM requires a verified Bytecode v2 artifact".into());
    }
    deserialize_bytecode_v2(&serialized)
}

/// Execute a previously verified QVM artifact through the QVM instruction engine.
pub(super) fn execute(path: &str) -> Result<(), String> {
    execute_with_output(path, &mut |line| println!("{line}"))
}

/// Execute a verified artifact with a caller-provided output sink.
/// This is the testable QVM runtime entry point used by the CLI wrapper.
pub(super) fn execute_with_output<F>(path: &str, output: &mut F) -> Result<(), String>
where
    F: FnMut(String),
{
    let code = load(path)?;
    executor::run_with_output_metered(&code, output, None)
}
