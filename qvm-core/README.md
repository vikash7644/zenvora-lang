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


## Experimental binary artifact codec

The standalone core now exposes `encode_program` and `decode_program` for its
own versioned QVM v1 binary container:

```rust
use qorvynt_qvm_core::{decode_program, encode_program, verify, Program, Vm};

let program = Program::new(/* instructions */);
let artifact = encode_program(&program)?;
let loaded = decode_program(&artifact)?;
let result = Vm::default().execute(&verify(loaded)?)?;
# Ok::<(), qorvynt_qvm_core::VmError>(())
```

The codec uses a fixed magic/version header, little-endian integer fields,
deterministic map ordering, UTF-8 validation, bounded artifact/string/collection
sizes, bounded nested values, strict opcode tags, and rejects truncation or
trailing bytes. Decoding performs the core's current structural verifier pass.

**Compatibility warning:** this is an experimental QVM-core-only container.
It is not the existing textual `QORVYNT_BYTECODE 2` format, is not yet wired
into the main compiler CLI, and is not frozen as a public stable artifact ABI.
The verifier remains a conservative linear structural preflight, not a full
control-flow-sensitive proof.
