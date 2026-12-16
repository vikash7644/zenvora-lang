# QORVYNT QVM Core

This crate is an isolated, dependency-free runtime foundation. It does not yet replace the production CLI executor in `src/main.rs`.

## Current scope

- Runtime values and deterministic map representation.
- Bounded operand stack and variable environment.
- Checked integer arithmetic.
- Instruction-step and gas limits.
- Structural bytecode verification before execution.
- A small executable instruction set with tests.

## Explicit limitations

- No bytecode v1/v2 decoder or encoder is wired into this crate yet.
- No function-call frames, host built-ins, contract storage adapter, or async host calls.
- `SetIndex` is intentionally rejected until the compiler can provide a verified mutable slot reference.
- The verifier is a structural preflight, not a complete control-flow/type proof.

Run with `cargo test --manifest-path qvm-core/Cargo.toml`.
