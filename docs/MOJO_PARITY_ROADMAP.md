# QORVYNT: Early Prototype to a Mojo-Class Ecosystem

Status: engineering target, not a completion claim. This roadmap is intentionally capability- and evidence-driven; source-line count is not a release criterion.

## North-star

Build a general-purpose language and developer ecosystem that can serve systems programming, AI/ML, GPU computing, games, web services, and safe smart-contract experiments. Mojo is a useful scale reference, not a promise of feature parity or a claim that the projects have equivalent maturity.

QORVYNT's canonical source extension is `.qv`. Rust may remain the bootstrap/reference host while the language and runtime are made correct; Rust independence is a later, separately tested milestone.

## Non-negotiable engineering rules

- Every claimed feature must have executable tests and user-facing documentation.
- Keep the compiler, bytecode format, QVM, standard library, tooling, and experimental domains as separately testable components.
- Preserve compatibility deliberately: version artifacts, document migrations, and reject malformed or unsupported inputs safely.
- Benchmark before optimizing. Publish reproducible workloads, hardware/runtime details, and baselines.
- No production, financial, hardware, network, or autonomous-agent capability is considered safe without threat modelling, permission boundaries, and independent review.
- Keep chain-specific consensus/networking outside the language repository. Contract-language support here means language/runtime semantics and portable interfaces, not a claim of a production chain.
- Do not inflate line counts with generated, duplicated, placeholder, or untested files.

## Baseline: known current position

The repository is an early Rust-hosted language prototype. It has a lexer/parser/compiler and CLI, a stack VM, v1/v2 bytecode paths, an evolving self-hosted frontend, a separate experimental `qvm-core` crate, a demo browser playground, module loading, examples, and CI.

Important boundaries remain: the full compiler is not self-hosted; the standalone QVM core does not yet load the production bytecode format or implement all host operations; the browser playground is not the real compiler; the type system and package/module model are not yet mature; native and GPU backends are not established; IDE support is not a complete language server/debugger. The detailed status ledger and executable tests remain authoritative when they differ from this summary.

## Milestone sequence and acceptance gates

### M0 — Reproducible baseline and repository hygiene
- Establish one known-good branch head and run every required CI workflow on that exact commit.
- Remove stale project identity and contradictory documentation; preserve `.qv` as the only source extension.
- Separate legacy chain implementation from language scope only after its destination and tests are verified.
- Publish a machine-readable feature inventory linked to tests.
- Gate: clean CI, reproducible build instructions, no undocumented release-critical failures.

### M1 — Language specification and frontend correctness
- Freeze lexical rules, grammar, operator precedence, evaluation order, mutability, scoping, imports, error semantics, and resource limits.
- Replace line-oriented parsing constraints with a location-aware syntax tree and recoverable diagnostics.
- Add parser fuzzing, property tests, golden diagnostics, Unicode and malformed-input coverage.
- Gate: spec examples compile exactly as documented; malformed inputs never panic or hang; stable diagnostic tests.

### M2 — Typed language and module/package system
- Define explicit types, inference boundaries, generics/traits or a documented alternative, ownership/borrowing or a simpler memory model, and effect boundaries.
- Add a semantic-analysis/type-checking pass separate from parsing and code generation.
- Specify package manifests, dependency resolution, lockfiles, module visibility, versioning, and reproducible builds.
- Gate: typed programs reject invalid operations before execution; dependency graph and builds are deterministic and bounded.

### M3 — Production-quality QVM and artifact contract
- Make the standalone QVM load the canonical versioned artifact directly, without invoking the source compiler.
- Specify stable binary framing, canonical encoding, validation, compatibility, resource accounting, and deterministic execution.
- Add call frames, host-function ABI, complete supported value semantics, exception/error propagation, and explicit memory management.
- Use control-flow-aware verification; enforce verified stack/resource bounds at runtime.
- Gate: differential compiler-vs-QVM tests, cross-version fixtures, fuzzing, adversarial resource tests, reproducible execution and independent security review before production claims.

### M4 — Standard library and developer tooling
- Build a documented, versioned standard library for collections, strings, files, processes, networking, concurrency, serialization, testing, and cryptography with safe capability boundaries.
- Deliver package manager, formatter, linter, language server (diagnostics/completion/navigation), debugger (breakpoints/stack/variables), test runner, profiler, and build tool.
- Gate: a clean sample project can be created, built, tested, debugged, packaged, and reproduced using documented commands.

### M5 — Native, WebAssembly, and performance
- Define an intermediate representation independent of the current Rust implementation.
- Implement a WebAssembly backend first for portable deployment; add native code generation only after semantics and ABI are stable.
- Add optimization passes with correctness-preserving tests and benchmark suites.
- Gate: backend parity against the reference VM, reproducible benchmarks, no unsupported optimization silently changing semantics.

### M6 — AI/ML, GPU, games, and domain libraries
- Add tensor and numerical abstractions, accelerator interfaces, GPU kernels, memory/layout semantics, and explicit device transfer.
- Add async/concurrency primitives and safe FFI/host APIs.
- Build game/rendering and web-service libraries as separately versioned packages, not hard-coded compiler features.
- Gate: working end-to-end sample applications, CPU fallback, hardware-independent CI tests, and documented hardware requirements. GPU claims require real hardware test evidence.

### M7 — Stable v1.0 and ecosystem maturity
- Freeze language and artifact compatibility policy; publish migration and deprecation rules.
- Complete security review, supply-chain controls, reproducible release builds, platform installers, and support policy.
- Maintain conformance suites, ecosystem packages, tutorials, and a public benchmark dashboard.
- Gate: all release checks green on one immutable commit, documented known limitations, signed artifacts, and no unresolved critical security findings.

## First implementation order

1. Audit current CI and reconcile the status ledger against the exact branch head.
2. Complete standalone QVM artifact loading and runtime parity before adding more language syntax.
3. Split the frontend into lexer, parser/AST, semantic analysis, IR, and backend modules.
4. Add static type checking and a real package/module model.
5. Implement formatter, LSP, debugger, and package tooling against stable compiler APIs.
6. Add WASM, then native/GPU work only when the shared IR and semantics are stable.

## Progress reporting format

For each work item, report: changed files, commit SHA, exact tests/workflows run, pass/fail state, known limitations, and the next blocked dependency. A queued workflow is not a pass. A documentation entry is not an implementation. A prototype is not production-ready.
