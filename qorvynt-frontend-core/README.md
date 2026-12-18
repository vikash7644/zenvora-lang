# QORVYNT Portable Frontend Core

This crate contains the portable source lexer and expression AST parser shared
by native QORVYNT compiler work and future browser/WASM frontend work. The parser
produces a host-independent expression tree; it does not yet replace the main
compiler's production expression parser.

## Scope

- Tokenizes integer, string, boolean, identifier, logical, arithmetic,
  comparison, grouping, indexing, and comma tokens.
- Preserves token columns for compiler diagnostics.
- Parses expressions into a host-independent AST with explicit precedence,
  calls, indexing, unary operators, and bounded nesting.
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

This crate is the lexer only. The statement compiler, language-level semantic checks, source-location-aware
error mapping, and lowering from the portable AST to production Bytecode v1/v2
remain in the main crate. The native compiler still uses its existing parser
until AST lowering and conformance parity are wired in. Passing the WASM check does
not mean browser-side `.qv` compilation is available yet.
