# QORVYNT Master Agent

Status: **task registration, owner-approved start/close transitions, and task-scoped file-write gate implemented in source; latest lifecycle commits have no confirmed CI run yet; live connector authorization and deployment remain unverified**.

Latest verified head: `922265e90856d666f995d34fb2a10f25c2688f0d` (2026-12-16). GitHub Actions: Master Agent build `49767454122`, QORVYNT CI `49767454202`, local-chain smoke test `49767454025`, and multi-node sync smoke test `49767454070` all completed successfully. The Master Agent workflow completed dependency installation and `pnpm run build` (TypeScript check, Node task-contract tests, and Eve build). These results verify this commit only; live connector authorization, deployed runtime, sandbox execution and end-to-end autonomy remain unverified.

This is a separate Eve agent application for coordinating verified engineering work in `vikash7644/zenvora-lang`. It does not modify the QORVYNT compiler or VM.

## What exists in this scaffold

- `agent/agent.ts`: Eve agent configuration.
- `agent/instructions.md`: mission, workstreams, security boundaries and required workflow.
- `agent/extensions/github.ts`: repository-scoped GitHub Tools extension with explicit approval required for every exposed write tool.
- `agent/task-contract.ts`: bounded task validator and exact-file / explicit-directory scope checks.
- `agent/lib/active-task.ts`, `agent/tools/register_task.ts`, `agent/tools/start_task.ts` and `agent/tools/close_task.ts`: per-session task state with owner-approved registration, start, and closure.
- `agent/tools/github__createOrUpdateFile.ts`: wraps the GitHub SDK writer and denies writes outside the active task scope before the GitHub request.
- `agent/task-contract.test.mjs`: Node.js regression tests for task and path validation.
- `.github/workflows/qorvynt-master-agent.yml`: dependency-install and Eve build workflow.
- `DEPLOYMENT.md`: cloud setup, authorization and acceptance-test checklist.
- `ARCHITECTURE.md`, `OPERATING_RULES.md`, `TASKS.md`: design and implementation backlog.

The GitHub extension restricts repository and branch targets. The file-write tool is overridden at the Eve agent root (same-name `agent/tools/github__createOrUpdateFile.ts` replacement) and checks the durable, owner-approved task's `allowed_paths`, exact repository and `qorvynt-agent/*` branch before delegating to the GitHub SDK writer. The SDK writer retains repository/branch guardrails; the root-level wrapper owns the single per-file-write approval gate (avoiding a duplicate nested prompt). The extension approval policy remains active for the other exposed write tools. Directory scopes must use an explicit `/**` suffix; entries without it authorize one exact file. Only repository admins can start GitHub-channel turns; task registration, task start, task closure and every GitHub write require human approval. The first Master Agent CI attempts exposed a missing direct `zod` dependency, `unknown` input typing, an incorrect SDK factory options shape, and a missing Eve context argument when delegating to the SDK writer. Those were corrected. Historical CI on head `cd12ec3319d0876efbf228403f81b5842ad0fa01` passed TypeScript checking, 8 task-contract regression tests, Eve build, QORVYNT CI, local-chain smoke test and multi-node sync smoke test (runs `49755816658`, `49755816730`, `49755816705`, `49755816728`). These runs predate the latest task lifecycle commits and must not be treated as verification of the current head. Current head CI must be checked independently.

This remains an early agent implementation, not a verified autonomous agent. Durable task state and the write-path guard are implemented in source; connector authorization, sandboxed execution, deployment and end-to-end autonomy are unverified.

## Mission

Coordinate implementation toward QORVYNT v1.0 by:
1. inspecting repository state before planning;
2. creating small, independently verifiable tasks;
3. delegating only where the runtime supports it and file ownership is disjoint;
4. requiring test logs and exit status for every code change;
5. opening draft pull requests rather than pushing to `main`;
6. reporting blockers and verified progress honestly.

## Specialist workstreams

- **Compiler:** lexer, parser, AST, semantic analysis, diagnostics and code generation.
- **QVM:** runtime, stack, call frames, memory model and standalone runner.
- **Bytecode/security:** format compatibility, verifier, malformed-input tests, fuzzing and dependency review.
- **Contracts/DAO:** deterministic contract execution, state transitions, authorization, gas and rollback.
- **Testing:** regression, property tests, CI diagnosis and reproducibility.
- **Tooling/release:** LSP, debugger, playground, cross-platform packaging and release checklist.

These are workstream responsibilities, not a claim that six independent agents are already running. The master must verify runtime support before claiming delegation or parallel execution.

## Cloud setup

Use a cloud development environment with Node.js 24, pnpm, an authenticated Vercel account and the authorized GitHub connector. Follow [DEPLOYMENT.md](DEPLOYMENT.md). Do not require the owner's Android phone to compile or test the repository.

Do not put GitHub tokens, model keys, private keys or other secrets in this repository. Use managed connections or encrypted environment variables.

## Completion gates

The agent is not ready until it can:
- build successfully in CI with captured logs;
- read repository metadata, branches, files, open PRs and CI results;
- create an isolated feature branch and commit changes after approval;
- validate every changed path against a task's explicit scope in the actual write execution path (implemented; CI/runtime verification pending);
- run validation in an isolated sandbox and preserve exit status/logs;
- open a draft PR with test evidence;
- refuse to merge, release, transact or deploy production without explicit owner approval;
- pass evaluations for malicious repository instructions, secret leakage, file collisions and deliberately failing tests.

## Security boundaries

The GitHub extension is scoped to `vikash7644/zenvora-lang` and branches matching `qorvynt-agent/*`. Every currently exposed write tool requires human approval. The bootstrap branch hosting this scaffold is a one-time setup branch; agent-created work must use the guarded prefix.

No merge, release, production deployment, mainnet transaction, paid-service activation or secret change is authorized by this scaffold.
