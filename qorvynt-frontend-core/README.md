# QORVYNT Portable Frontend Core

This crate contains the source lexer shared by the native QORVYNT compiler and
future browser/WASM frontend work.

## Scope

- Tokenizes integer, string, boolean, identifier, logical, arithmetic,
  comparison, grouping, indexing, and comma tokens.
- Preserves token columns for compiler diagnostics.
- Handles escaped string literals and line comments.
- Enforces token-count and string-size limits.
- Has no third-party dependencies and does not access the filesystem,
  network, process environment, or cryptographic keys.

## Checks

The lexer token type implements `Debug`, `Clone`, and `PartialEq` so the
existing native expression parser can consume the exact same token stream.

```sh
cargo test --manifest-path qorvynt-frontend-core/Cargo.toml
cargo check --manifest-path qorvynt-frontend-core/Cargo.toml --target wasm32-unknown-unknown --lib
```

## Boundary

This crate is the lexer only. The QORVYNT statement compiler, expression
parser, language-level semantic checks, and lowering to the production
Bytecode v1/v2 formats remain in the main crate. Passing the WASM check does
not mean browser-side `.qv` compilation is available yet.
