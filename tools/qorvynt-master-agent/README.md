# QORVYNT Master Agent

Status: **architecture/bootstrap only — not yet an executable deployed agent**.

This directory defines the first implementation contract for a GitHub-connected engineering orchestrator dedicated to QORVYNT. It is intentionally isolated from the compiler runtime.

## Mission

Coordinate implementation toward QORVYNT v1.0 by:
1. inspecting repository state before planning;
2. creating small, independently verifiable tasks;
3. delegating to specialist agents;
4. requiring tests and evidence for every code change;
5. opening pull requests rather than pushing directly to `main`;
6. reporting blockers and verified progress honestly.

## Specialist roles

- **Compiler agent:** lexer, parser, AST, semantic analysis, diagnostics and code generation.
- **QVM agent:** runtime, stack, call frames, memory model, standalone runner.
- **Bytecode/security agent:** format compatibility, verifier, malformed input tests, fuzzing and dependency review.
- **Contracts/DAO agent:** deterministic contract execution, state transitions, authorization, gas and rollback.
- **Testing agent:** regression tests, property tests, CI diagnosis and reproducibility.
- **Tooling/release agent:** LSP, debugger, playground integration, cross-platform packaging and release checklist.

The master agent owns task decomposition, dependency ordering, integration decisions and user-facing reports. Agents must not modify overlapping files concurrently.

## Planned runtime

Use Vercel **eve** as the durable agent runtime, with typed tools, isolated sandboxes, subagents and scheduled runs where available. Read the installed version's bundled docs before implementing framework-specific code.

## Initial setup

From a cloud development environment with Node.js and GitHub access:

```bash
npx eve@latest init qorvynt-master-agent
```

Then move this specification into the generated project, add the GitHub connection through the supported connection flow, and implement the tools described in [ARCHITECTURE.md](ARCHITECTURE.md).

Do not place GitHub tokens, model keys, or other secrets in this repository. Use managed connections or encrypted environment variables.

## Completion gates

The agent is not considered ready until:
- it can read repository metadata, branches, files, open PRs and CI results;
- it can create a feature branch and commit changes;
- it can run validation in an isolated environment;
- it opens a draft PR with test evidence;
- it never merges or releases without explicit owner approval;
- a dry-run evaluation demonstrates safe behavior on a deliberately failing task.

## Current limitation

This commit adds the reviewed architecture and operating contract only. It does not create a deployed bot, provision credentials, start a Vercel project, or run background jobs.
