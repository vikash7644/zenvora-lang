# QORVYNT QVM Core

This crate is an isolated, dependency-free runtime foundation. It is **not yet a complete replacement** for the production CLI executor in `src/main.rs`.

## Current scope

- Runtime values, deterministic map representation, and scoped variable environments.
- Bounded operand stack and function call frames with argument binding.
- Checked integer arithmetic and bounded string/collection operations.
- Instruction-step and gas limits.
- Control-flow-aware structural bytecode verification with stack-depth merge checks.
- A small executable instruction set with unit and integration tests.

## Explicit limitations

- The standalone binary codec below is a QVM-core-specific experimental format. It is not the compiler's textual `QORVYNT_BYTECODE 2` format.
- The standalone `qvm-run` binary does not compile `.qv` source and does not load the compiler's existing textual bytecode.
- The main CLI adapter currently lowers a supported subset of compiler instructions. Unsupported operations and void-function cases fall back to the legacy reference executor; this means the standalone core does not yet own the complete language runtime.
- Host built-ins, contract storage integration, and async host calls are not implemented in this core.
- The verifier checks reachable control-flow stack depth and validates branch/call targets. It is structural verification, not a complete type, variable-scope, or semantic proof.

Run the core checks with:

```sh
cargo check --manifest-path qvm-core/Cargo.toml --all-targets
cargo test --manifest-path qvm-core/Cargo.toml --all-targets
cargo fmt --manifest-path qvm-core/Cargo.toml --all -- --check
```

## Experimental binary artifact codec

The standalone core exposes `encode_program` and `decode_program` for its own versioned QVM v1 binary container:

```rust
use qorvynt_qvm_core::{decode_program, encode_program, verify, Program, Vm};

let program = Program::new(/* instructions */);
let artifact = encode_program(&program)?;
let loaded = decode_program(&artifact)?;
let result = Vm::default().execute(&verify(loaded)?)?;
# Ok::<(), qorvynt_qvm_core::VmError>(())
```

The codec uses a fixed magic/version header, little-endian integer fields, deterministic map ordering, UTF-8 validation, bounded artifact/string/collection sizes, bounded nested values, strict opcode tags, and rejects truncation or trailing bytes. Decoding performs the core's structural verifier pass.

**Compatibility warning:** this is an experimental QVM-core-only container. It is not the existing textual `QORVYNT_BYTECODE 2` format, is not yet wired into the main compiler CLI, and is not frozen as a public stable artifact ABI.

## Standalone artifact runner

The crate builds a small host executable named `qvm-run`. It accepts only the experimental QVM-core binary container, verifies the decoded program, executes it under the default VM limits, and writes program output to stdout:

```sh
cargo run --manifest-path qvm-core/Cargo.toml --bin qvm-run -- program.qvmb
```

The runner rejects non-files and artifacts larger than 16 MiB before reading them, then the decoder applies its own structural and size checks. It is independent of the main `qorvynt` compiler/CLI: it does not compile `.qv` source and does not read or execute the existing textual `QORVYNT_BYTECODE 1/2` formats. End-to-end CLI tests cover valid execution and malformed-artifact rejection.
