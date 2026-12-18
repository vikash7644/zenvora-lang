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
- `SetIndex` updates a named array or map binding with bounded collection and value sizes; array indices and map keys are type-checked.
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


## WebAssembly target status

The standalone core library is kept free of host filesystem, process, network,
and cryptographic-key dependencies. CI now checks the library target for
`wasm32-unknown-unknown` in addition to native tests:

```sh
rustup target add wasm32-unknown-unknown
cargo check --manifest-path qvm-core/Cargo.toml --target wasm32-unknown-unknown --lib
```

This is a **WASM compilation gate for the isolated QVM core only**. It does not
compile QORVYNT `.qv` source in a browser, expose JavaScript bindings, or make
the full compiler/CLI WASM-compatible. The main compiler's lexer/parser,
legacy bytecode bridge, host built-ins, and the compiler API still need a
separate portable frontend/runtime adapter and end-to-end tests before a web
playground can execute programs safely.


## Standalone artifact runner

The crate also builds a small host executable named `qvm-run`. It accepts
only the experimental QVM-core binary container described above, verifies the
decoded program, executes it under the default VM limits, and writes program
output to stdout:

```sh
cargo run --manifest-path qvm-core/Cargo.toml --bin qvm-run -- program.qvmb
```

The runner rejects non-files and artifacts larger than 16 MiB before reading
them, then the decoder applies its own structural and size checks. This runner
is independent of the main `qorvynt` compiler/CLI: it does not compile `.qv`
source and does not read or execute the existing textual
`QORVYNT_BYTECODE 1/2` formats. End-to-end CLI tests cover valid execution
and malformed-artifact rejection.
