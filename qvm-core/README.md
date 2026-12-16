# QORVYNT QVM Core

This crate contains the compiler-independent instruction model and bytecode
control-flow verifier shared by the QORVYNT compiler and virtual machine.

## Public API

- `Op`: the instruction representation used by compiled programs.
- `Value`: the runtime value representation.
- `verify_bytecode(&[Op])`: checks instruction count, function entry metadata,
  jump targets, control-flow regions, stack effects, return paths, and stack
  depth before an instruction stream is executed.

The verifier does not execute instructions, read files, print output, or call
host functions. It is deliberately deterministic and has no third-party
dependencies.

## Current extraction boundary

The reference CLI still owns Bytecode v2 file parsing/serialization, runtime
execution, builtins, host output, and contract gas integration. The core crate
is the first reusable layer, not yet a standalone QVM executable.

Run the focused checks from the repository root:

```sh
cargo test -p qorvynt-qvm-core
cargo clippy -p qorvynt-qvm-core --all-targets -- -D warnings
cargo fmt --manifest-path qvm-core/Cargo.toml --package qorvynt-qvm-core -- --check
```
