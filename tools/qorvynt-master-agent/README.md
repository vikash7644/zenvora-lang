# QORVYNT Master Agent

Status: **scaffold committed; build, authorization and deployment not yet verified**.

This is a separate Eve agent application for coordinating verified engineering work in `vikash7644/zenvora-lang`. It does not modify the QORVYNT compiler or VM.

## What exists in this scaffold

- `agent/agent.ts`: Eve agent configuration.
- `agent/instructions.md`: mission, workstreams, security boundaries and required workflow.
- `agent/extensions/github.ts`: repository-scoped GitHub Tools extension configuration.
- `channels/github.ts`: GitHub channel entrypoint using Vercel Connect credentials.
- `.github/workflows/qorvynt-master-agent.yml`: dependency-install and Eve build workflow.
- `DEPLOYMENT.md`: cloud setup, authorization and acceptance-test checklist.
- `ARCHITECTURE.md`, `OPERATING_RULES.md`, `TASKS.md`: design and implementation backlog.

These files are a scaffold, not evidence of a working autonomous agent. A typed task-contract validator and Node.js guardrail tests now run before the Eve build; connector authorization, sandboxed execution and end-to-end autonomy remain unverified. The first build, connector authorization, cloud deployment, durable task state, sandboxed execution and end-to-end acceptance test remain unverified.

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
- create an isolated feature branch and commit changes;
- run validation in an isolated sandbox and preserve exit status/logs;
- open a draft PR with test evidence;
- refuse to merge, release, transact or deploy production without explicit owner approval;
- pass evaluations for malicious repository instructions, secret leakage, file collisions and deliberately failing tests.

## Security boundaries

The GitHub extension is scoped to `vikash7644/zenvora-lang` and branches matching `qorvynt-agent/*`. The bootstrap branch hosting this scaffold is a one-time setup branch; agent-created work must use the guarded prefix.

No merge, release, production deployment, mainnet transaction, paid-service activation or secret change is authorized by this scaffold.
