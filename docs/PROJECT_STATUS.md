# QORVYNT Lang — Mission Status and Completion Gate

Last audited: 2026-11-21  
Scope: QORVYNT compiler work on the `qorvynt/qvm-compiler-cli` pull request; this ledger is a working checklist, not a claim that the project is complete.

## Status meanings

- **Implemented, needs current CI proof**: code and tests exist; the current revision still needs green CI.
- **Prototype / partial**: useful functionality exists, but known limitations remain.
- **Pending**: not complete enough to claim release-ready.
- **Out of scope for QORVYNT Lang**: chain-specific work must live in a separate, independently verified chain repository.

## QORVYNT identity and independence milestone (2026-11-21)

- [x] Rename the root Rust package and canonical executable from the former Zenvora identity to `qorvynt`.
- [x] Update CLI tests, release/build workflows, integration smoke workflows, and docs to invoke `qorvynt`.
- [x] Make `QORVYNT_BYTECODE 1/2` the canonical emitted format headers.
- [x] Keep old `ZENVORA_BYTECODE 1/2` files readable as a migration-only compatibility path; the compiler emits only QORVYNT headers.
- [ ] Remove old chain-specific runtime modules and CLI commands from the language compiler; chain code must live in its own repository.
- [ ] Complete the self-hosted compiler and QVM bootstrap so a clean environment can build and run QORVYNT without the Rust reference host.
- [ ] Rename the GitHub repository itself and migrate Pages/release URLs after the code and CI rename is verified.

**Boundary:** package/CLI/bytecode identity is being migrated; QORVYNT is not yet Rust-independent and the old chain modules are not yet fully separated.

## QORVYNT Virtual Machine (QVM) milestone (2026-11-21)

- [x] Add explicit `--qvm-compile <file.qv> <output.qvmb>` command using the compiler's Bytecode v2 layout and verifier.
- [x] Add explicit `--qvm-run <file.qvmb>` command that accepts v2 only and routes the verified instruction stream through the existing VM engine.
- [x] Add a round-trip regression test for source → QVM artifact → verified load → execution, plus a v1 rejection check.
- [x] Document the current pipeline and engineering gates in [QVM.md](QVM.md).
- [ ] Extract the runtime value model, opcodes, and execution loop from `src/main.rs` into a dedicated QVM module.
- [ ] Build and test a standalone QVM library/runner that loads artifacts without invoking the source compiler.
- [ ] Freeze and independently review the bytecode contract before defining a stable binary artifact format.
- [ ] Complete a clean-environment self-hosted compiler bootstrap before claiming Rust independence.

**Boundary:** QVM currently reuses the Rust-hosted VM implementation. The new CLI is an explicit verified v2 path, not a standalone VM or Rust-independent compiler.

## Current gate: Bytecode v2

- [x] Add regression tests for malformed instruction records, invalid jump operands, builtin stack underflow, `RETURN` in main, function fallthrough, invalid parameter identifiers, and parser/serializer round trips.
- [x] Add source-vs-bytecode-v2 execution comparison tests for collections/builtins/functions, branch/loop output, `break`/`continue`, recursive returns, and runtime-error parity.
- [x] Fix escaped newline sequences in the regression fixtures (commit `b340e2a02240943836d4e2325edb7ea96ade5445`).
- [x] Correct both source-vs-v2 regression tests to call the v2 decoder, not the legacy v1 decoder (commit `38b701ad9758f9a5fd85dc2a6ee20ed56ce1d67e`).
- [x] Historical baseline: main compiler/VM CI passed on commit `ef45ff34dc05003d58db468c194b4f31413babec`; newer verification is recorded below.
- [x] Historical baseline: bounded parser/verifier/serializer fuzz campaign passed on commit `ef45ff34dc05003d58db468c194b4f31413babec`; newer fuzz verification is tracked below.
- [x] No compile, Clippy, unit-test, fuzz, or example failures were reported by these two workflows on that commit.
- [x] Verify verifier coverage for jump/function boundaries, stack underflow, stack depth at control-flow joins, call target/argument counts, return-kind consistency, unreachable regions, and resource limits (regression cases are in `src/bytecode_v2.rs`).
- [x] Review/add differential coverage for nested calls, strings, collections, short-circuit branches, loops, `break`/`continue`, recursive returns, and runtime-error parity.
- [x] Historical bounded Bytecode v2 fuzz campaign passed on source commit `d61a4a37d71e8a2d3fde8dc0b7fb5e33b93fa95b` (run [39365146054](https://github.com/vikash7644/zenvora-lang/actions/runs/39365146054)).
- [x] Bounded Bytecode v2 fuzz campaign passed on compiler-source SHA `38a3afe778aeb3e68693813b448a4b2d52375473` (run [39368477353](https://github.com/vikash7644/zenvora-lang/actions/runs/39368477353)). Later changes only updated test scripts/workflow/docs, not compiler source.
- [ ] Do not call Bytecode v2 stable or production-safe; its format is experimental.

Main CI passed on commit `b818e1dabd7b1ebfb2e0be4fcc8900fd5077e939` (run [39368838438](https://github.com/vikash7644/zenvora-lang/actions/runs/39368838438)). It passed compiler/VM checks, Clippy, all tests including contract runtime and artifact ABI tests, optimized CLI build, `cargo package --locked`, compiler API smoke tests, editor validation, VSIX packaging/upload, all checked-in `.qv` examples, persistent contract CLI rollback/gas tests, and contract ABI/bytecode artifact CLI integration. The bounded Bytecode v2 fuzz campaign passed on compiler-source SHA `38a3afe778aeb3e68693813b448a4b2d52375473` (run [39368477353](https://github.com/vikash7644/zenvora-lang/actions/runs/39368477353)); subsequent changes only touched scripts, workflow wiring, and documentation.

## Contract runtime implementation slice (2026-10-20)

- Added `src/contract_runtime.rs`: the Rust compiler/VM now executes contract `action` and `view` calls against persisted integer state. Actions commit through isolated state overlays; failed execution/out-of-gas leaves prior state unchanged; views do not commit and cannot invoke actions.
- The VM has an opt-in deterministic gas-metered execution path: base gas is charged once, then each executed opcode is charged using the versioned integer schedule. This is an experimental local schedule, not an activated blockchain protocol parameter.
- Added `qorvynt --contract-run <file.qv> <contract-id> <snapshot.bin> <action|view> <method(args)> [gas-limit]` with versioned atomic snapshots. CI verifies persistent actions, view results, gas reporting, and no snapshot change on out-of-gas.
- Added `replay_block` to replay ordered contract calls on a candidate state and publish it only when every call succeeds and the final state root matches the supplied commitment. This is a local contract-call replay harness, not full signed block/consensus replay.
- Added `qorvynt --contract-artifact <contract.qv> <artifact.json>`: emits ABI metadata, source SHA-256, compiler version, and verifier-checked Bytecode v2. ABI output is experimental and currently reports state as integer and method types as dynamic; it is not a chain deployment format.
- Storage/gas tests, contract action/view tests, artifact tests, and the CLI integration test passed in main CI run [39368613130](https://github.com/vikash7644/zenvora-lang/actions/runs/39368613130). Bytecode v2 fuzz is still running on matching compiler-source revision [39368477353](https://github.com/vikash7644/zenvora-lang/actions/runs/39368477353).
- Still pending: signed contract-call transaction envelope and signer authorization, fee reservation/settlement, chain-specific transaction receipts and replay integration, broad typed state (arrays/maps/strings), real-compiler browser playground backend, deployment ABI freeze and on-chain deployment/verification, independent security review. BHYVORIX Chain must live in its own repository; `vikash7644/bhyvorix-chain` has not been created/verified yet.

## Language feature and release checklist

| Area | Current assessment | Remaining completion gate |
|---|---|---|
| Variables, integer values, booleans, strings, operators | Implemented in compiler/VM; current revision still requires CI proof | Confirm all operators, overflow/division errors, diagnostics, and edge cases in tests |
| if/otherwise, repeat, break/continue | Implemented | Verify nested control flow, early exits, loop safety, and VM parity |
| Functions and return values | Implemented | Verify recursion, argument errors, local/global binding rules, and all return paths |
| Arrays, maps, indexing, mutation helpers | Implemented | Verify bounds/type errors, nested values, size limits, and source/VM equivalence |
| Standard library | Broad set implemented | Inventory every builtin against tests and docs; check errors, overflow, and bounds |
| Relative modules | Implemented with regression tests | Relative paths, absolute/drive-prefixed path rejection, duplicate imports, cycles, missing modules, malformed directives, UTF-8, per-file/depth limits, and expanded-size limits are tested |
| Bytecode v1 | Existing format/loader | Keep compatibility tests and document its limits; do not confuse it with v2 |
| Bytecode v2 | Experimental; current main CI passes regression tests; bounded fuzz run still in progress | Keep differential/property coverage growing; format freeze and independent security review remain required before stability claims |
| Contract/state/action/view syntax | Integer state/actions/views now execute through Rust VM with atomic local snapshots and deterministic gas; local replay-root checks and experimental ABI artifact exist | Signed transaction authorization, fee settlement, chain replay integration, typed state, deployable ABI freeze, on-chain deployment and independent review remain pending |
| CLI/project scaffolding | Implemented with regression tests | `--new` creates runnable files, validates names, and refuses to overwrite an existing project path |
| Browser playground | Separate JavaScript demo with regression-tested variables, expressions, branching, loops, functions/recursion, collections, and selected builtins; not the Rust compiler/VM | Keep the limitations visible; build a real WASM or secure backend integration and differential-test it against the compiler |
| Websites, games, AI agents | Not supported as full first-class capabilities yet | Needs standard libraries/runtime APIs, project templates, rendering/game support, and safe tool/network integration |
| Documentation and examples | Existing docs/examples; CI now executes every checked-in `.qv` example | Continue reconciling feature claims with executable tests and clearly label prototype limitations |
| Editor support | VS Code `.qv` language registration, TextMate grammar, bracket/comment configuration, and automated metadata/regex validation implemented; CI passed on `bc9bda48c013183424e98c6d695a590264ced6cc` | Language server, diagnostics, completion, debugging, Marketplace packaging/publishing, and upstream GitHub Linguist recognition are still pending |
| Release readiness | Not complete | All required CI green on one commit, examples verified, security/limitations reviewed, release checklist completed |

## Latest verification (2026-10-20)

- Main CI passed on commit `b818e1dabd7b1ebfb2e0be4fcc8900fd5077e939` (run [39368838438](https://github.com/vikash7644/zenvora-lang/actions/runs/39368838438)). This includes compiler/VM check, Clippy, all tests, optimized CLI build, full `cargo package --locked` verification, every checked-in `.qv` example executed through the optimized release CLI, bytecode v1/v2 smoke tests, compiler API smoke tests, editor-support validation, VSIX packaging/upload, contract CLI persistence/gas/rollback, and ABI/bytecode artifact CLI integration.
- Interpreter MVP and editor-validation jobs passed on the same commit. The compiler change removes an unnecessary unconditional jump after a terminating `if` branch and computes function fallthrough before relocating local jump targets. This fixed a Bytecode v2 rejection of recursive functions with value returns in both `if/otherwise` branches.
- Added differential Bytecode v2 tests for nested calls, map/array built-ins, runtime-error parity, `break`/`continue`, and recursive returns. Main CI passes on the current source revision.
- VS Code editor source is in `editors/vscode/`; the extension is not yet published to the Marketplace, and GitHub Linguist recognition remains an upstream task.
- Bounded Bytecode v2 fuzz passed on compiler-source SHA `38a3afe778aeb3e68693813b448a4b2d52375473` (run [39368477353](https://github.com/vikash7644/zenvora-lang/actions/runs/39368477353)). CI caught and helped fix a contract artifact test-fixture newline bug and an incorrect persistent CLI expected value. Stable v1 remains blocked by signed contract transactions/fees, chain replay integration, real-compiler playground, production ABI/deployment, and independent security review.

## Latest verification (2026-10-23)

- Commit `fc3ea24e7b96ed7b62a5c44b29b7b986a37de173` added a reserved-parameter-identifier regression test but its first CI run failed because the test referenced the private helper without the `super::` module path.
- Fixed the test scope in commit `ee833344bbb4a327532b8b2cceee9c283fcba841`.
- Main CI passed on `ee833344bbb4a327532b8b2cceee9c283fcba841` (run [39933749386](https://github.com/vikash7644/zenvora-lang/actions/runs/39933749386)).
- The bounded Bytecode v2 fuzz workflow later completed successfully on compiler-source SHA `ee833344bbb4a327532b8b2cceee9c283fcba841` (run [39933749441](https://github.com/vikash7644/zenvora-lang/actions/runs/39933749441)). This is a successful fuzz result for that source SHA, not for every later commit.

- Browser playground map handling was hardened so keys such as `__proto__` and `constructor` are stored as ordinary map keys and inherited object properties are not mistaken for user keys. Regression coverage added in commit `c4434455c810e99e44f23eeb99f37c2c51db218b`; playground CI passed on that commit (run [39934086610](https://github.com/vikash7644/zenvora-lang/actions/runs/39934086610)). This remains a browser syntax demo, not the real Rust compiler backend.

- Added a contract replay regression test proving that if a later call fails, earlier candidate writes are not published; commit `c5a909b578b11cf0ba5e0e504aecb4493d3a1344`. CI for this new commit is pending, so this test is not yet recorded as passing.

- Latest verification update: main CI passed on `525ad60fcd492a84d0dbdacb61c79831a4a0aa21` (run [39935401105](https://github.com/vikash7644/zenvora-lang/actions/runs/39935401105)). This includes the duplicate contract state declaration regression test; duplicate declarations are rejected and the test asserts storage remains unchanged. The earlier CI for the immediate implementation commit was cancelled by the subsequent fixture correction, so use the successful run on `525ad60f...` as evidence.

## Required CI evidence before calling the current milestone complete

1. Main workflow is green on the latest `main` SHA, including `cargo check --locked --all-targets`, Clippy, all tests, optimized release build, `cargo package --locked`, examples, CLI checks, bytecode v1/v2 smoke tests, compiler API smoke tests, and editor metadata/regex validation.
2. Bytecode v2 fuzz workflow is green on that same SHA (or its explicitly documented matching source SHA). Historical run passed on `d61a4a37d71e8a2d3fde8dc0b7fb5e33b93fa95b`; current source SHA `ee833344bbb4a327532b8b2cceee9c283fcba841` is still pending.
3. Any red check has a root cause, a committed fix, and a rerun showing green.
4. No claim of production readiness based only on unit tests or a queued workflow.

## Scope order

1. Keep the Bytecode v2 regression and bounded-fuzz gate green; the format remains experimental.
2. Continue the compiler/VM feature-by-feature audit and fix gaps found by tests.
3. Close module, standard-library, CLI, docs, and example mismatches.
4. Replace the demo-only playground execution path with a secure real-compiler integration and test parity.
5. Implement and independently test contract state persistence, atomic rollback, authorization, deterministic gas, ABI, and deployment before describing contracts as production-ready.
6. Finish editor/LSP and release packaging, then complete the release checklist.
7. Only after QORVYNT Lang's release gate is met, move chain work to the separate BHYVORIX Chain repository. Do not mix chain branding into the QORVYNT Lang name.

## Continuity note

At each work session, read this file and inspect the latest Actions runs before choosing the next unfinished task. Update this ledger only when there is concrete evidence of progress. A queued run is not a passing run, and a code commit is not the same as a verified feature.


## Current verification and engineering status (2026-12-18)

This section supersedes older dated status snapshots above when they conflict. Historical entries are retained as historical evidence, not as current verification.

### Verified main-branch changes

- QVM bounded function calls and returns were merged in PR #131.
- CI workflow deduplication and path filtering were merged in PRs #132 and #133.
- Compiler API identity consistency was merged in PR #134.
- Bounded string concatenation was merged in PR #135.
- QVM short-circuit boolean execution was merged in PR #136 at commit `4849a09e93b391ab18e9f08b25effb8f5797aee8`.
- Bounded indexed array and map mutation was merged in PR #138 at commit `f846a0a16e47b8e4d39491804c15f518db6dde3f`. The implementation covers standalone and embedded QVM runtime paths, verifier and artifact codec support, compiler adapter lowering, and runtime/limit/round-trip/compiler integration tests.
- PR #138's six functional/release workflows and CodeQL completed successfully on head `565b762fe12d3ebbcbfab4f1e42593f322cd7212`. After merge, main-branch workflows were queued or running at the time of this audit; they must be checked again before claiming post-merge CI is green.
- Older overlapping PR #137 was closed as superseded by #138. It was not merged.

### Current technical boundaries

- Canonical source files use `.qv`; `.zvb`, `.zvr`, and `.zv2b` are artifact/store extensions and must not be renamed as source files.
- The self-hosted frontend at `compiler/parser.qv` is QORVYNT-written, but CI still invokes it through the Rust reference host and uses Rust tooling for plan translation and execution. A Rust-free Stage 1/Stage 2 bootstrap is **not complete**.
- The browser playground remains a subset JavaScript demo runner, not the canonical Rust compiler/QVM.
- The standalone QVM now covers bounded function calls, string concatenation, short-circuit boolean branches, and indexed array/map mutation. Builtin parity and complete compiler-to-QVM instruction coverage still require a systematic audit.
- Bytecode v2 remains experimental; passing CI does not constitute a frozen format or independent security review.
- Contract deployment/runtime, DAIO governance, desktop IDE/installer, and broader omni-domain APIs remain prototype or integration work. Do not describe them as production-ready.

### Next engineering gates

1. Verify every post-merge workflow on main commit `f846a0a16e47b8e4d39491804c15f518db6dde3f`; fix any regression before proceeding.
2. Audit the compiler `Op` set against standalone QVM instructions and add bounded implementations plus differential tests for the highest-value unsupported builtins/operations.
3. Review stale open PRs against current main before porting any useful isolated changes. Do not merge old-base branches wholesale.
4. Complete the canonical `.qv` migration audit across source examples, CLI, modules, editor metadata, docs, and CI; preserve bytecode/store extensions.
5. Replace the browser demo runner with a real compiler integration or keep its limitations prominent until parity exists.
6. Complete a clean-runner Rust-free Stage 1/Stage 2 bootstrap before claiming self-hosting.
7. Keep contract, DAIO, chain, and desktop release claims gated on independent tests, security boundaries, and end-to-end CI.

A queued or running workflow is not a pass. A merged PR is not a release-readiness claim. Update this section only when new evidence is available.
