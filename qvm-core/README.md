# QORVYNT QVM Core

This dependency-free crate is the shared foundation for QORVYNT's virtual machine.

It currently provides:
- Public `Op` instruction and `Value` runtime types.
- Recursive runtime value depth and estimated-size accounting.
- Bounded operand-stack push/pop helpers with byte accounting.
- Variable binding and call-frame state memory accounting.
- Bounded indexed array/map mutation and QORVYNT value display formatting.

The interpreter execution loop is now in the main package's `src/qvm/runtime.rs`; builtin dispatch crosses an injected host callback, while the CLI still supplies the current builtin implementation. Variable environments, bytecode decoder/verifier, compiler, host I/O, and standalone runner remain hosted by the CLI. Do not describe this crate as a complete or independently runnable VM yet.

This crate is currently a local path dependency of the CLI. Publish this crate first before publishing the CLI package to crates.io.

Run its isolated checks with:

```sh
cargo test --manifest-path qvm-core/Cargo.toml
cargo check --manifest-path qvm-core/Cargo.toml
```
