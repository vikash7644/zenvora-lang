# QORVYNT Compatibility Policy

## Source files

The canonical QORVYNT source extension is .qv. New source examples, editor support, CLI documentation, and tutorials must use .qv. Historical project names may appear only where needed to explain repository history or legacy metadata.

Do not rename bytecode or store formats merely because their established extensions contain the characters .zv (for example, .zvb, .zvr, or .zv2b). Those are not QORVYNT source-file extensions.

## Language compatibility

The language is pre-1.0. Syntax, compiler diagnostics, standard-library behavior, and CLI flags may change. Check release notes and conformance tests for the exact version being used.

## Bytecode compatibility

Bytecode formats are versioned separately from source syntax. Do not assume bytecode produced by one compiler release can be loaded by another. Use the matching compiler/VM version and consult the bytecode format documents in this repository.

## Cloud API compatibility

The cloud API is experimental. Its endpoint and response contracts are not stable until a versioned public specification and end-to-end release tests are published.

## Platform compatibility

Use only operating systems and CPU architectures for which the selected GitHub Release publishes an asset. A successful CI build on one platform does not imply support on every platform.
