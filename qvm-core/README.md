# QORVYNT QVM Core

This crate is the first compiler-independent layer of the QORVYNT virtual machine.

## Public API

- `Op`: the VM instruction representation shared by compiler output and execution.
- `Value`: runtime values for integers, strings, booleans, arrays and ordered maps.

The types deliberately preserve the instruction variants and value shapes used by the existing CLI. The root CLI currently imports them through `src/qvm.rs`.

## What is not extracted yet

This crate does not yet execute instructions, read bytecode files, verify serialized artifacts, expose gas metering, or provide a standalone `qvm` executable. Those operations remain in the reference CLI. Do not treat this crate alone as a complete VM.

## Validation

Run from the repository root:

```sh
cargo test -p qorvynt-qvm-core
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

The dedicated `.github/workflows/qvm-core.yml` workflow runs formatting, workspace tests and Clippy on relevant pull requests and pushes to the extraction branch.
