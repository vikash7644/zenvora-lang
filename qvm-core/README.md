# QORVYNT QVM Core

This crate is the first extraction boundary for QORVYNT's virtual machine.

It currently provides dependency-free public Op and Value types only. The instruction executor, bytecode decoder/verifier, compiler, host I/O, and standalone runner remain in the main qorvynt package. Do not describe this crate as a complete VM until those components have been extracted and tested independently.

Run its isolated checks with:

```sh
cargo test --manifest-path qvm-core/Cargo.toml
cargo check --manifest-path qvm-core/Cargo.toml
```
