# Known Limitations

This document describes important project-level limitations. Check current release notes and CI results for changes.

- QORVYNT is a pre-1.0, actively developed language, not a stable production platform.
- The compiler implementation is Rust-hosted; a completed Rust-independent self-hosting bootstrap is not available.
- The browser playground is a limited syntax demo, not the canonical compiler or QVM.
- The Cloud Worker is a foundation. Without a deployed compiler service binding named COMPILER, POST /v1/compile returns HTTP 503.
- The cloud API's successful compiler response contract, authentication, rate limiting, abuse controls, and production operations are not yet a stable public service.
- Contract and chain-related syntax/material in this repository is experimental and is not a production smart-contract deployment toolchain or live blockchain.
- Bytecode compatibility must be checked against the matching compiler/VM version.
- Platform support is limited to operating systems and CPU architectures with verified release assets.

Do not infer that a planned roadmap item is implemented. Consult PROJECT_STATUS.md, PUBLIC_LAUNCH_CHECKLIST.md, release notes, and exact-commit workflow results.
