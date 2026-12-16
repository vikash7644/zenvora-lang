# Master Agent implementation backlog

This backlog tracks the agent system itself. It distinguishes committed scaffold from capabilities that have actually been built, authorized or exercised.

## Agent scaffold

- [x] Add Eve application package manifest and agent definition (build not yet verified).
- [x] Add repository-scoped GitHub Tools extension configuration.
- [x] Add GitHub channel entrypoint using Vercel Connect credentials.
- [x] Add CI workflow definition for dependency installation and Eve build (no run observed yet).
- [x] Document cloud deployment and connector authorization requirements.
- [x] Define safety/acceptance evaluations for secrets, prompt injection, branch scope, file scope, collisions, test failures and approval gates.
- [x] Record an evidence-based QORVYNT main-branch baseline audit in [BASELINE_AUDIT.md](BASELINE_AUDIT.md).

## Task contract and branch policy

- [x] Add a JSON Schema for bounded engineering tasks, including allowed paths, acceptance criteria, test commands, risk, status and evidence.\n- [x] Add TypeScript task validation and explicit repository/branch/path authorization helpers.\n- [x] Add Node.js tests for task validation, evidence requirements, path traversal, branch scope and task path scope.\n- [x] Run the five task-contract tests locally: 5 passed, 0 failed (Node.js 22.16.0).\n- [x] Run strict TypeScript checking for the task-contract module locally: passed (TypeScript 5.8.3).\n- [x] Run task-contract tests before the Eve build in CI.
- [x] Document that `qorvynt-agent/*` is a Git branch-name pattern, not a directory glob; require both branch and per-task path authorization.

## Runtime and autonomy — implementation in progress

- [x] Verify Eve's documented extension override precedence and the GitHub SDK's named tool factory.
- [x] Add per-session durable active-task state using Eve `defineState`.
- [x] Restrict GitHub-channel access to repository admins before task approval can be requested.
- [x] Add `register_task`, which validates the contract and requires owner approval before activating the task.
- [x] Override `github__createOrUpdateFile` at the agent root; reject missing, non-queued or out-of-scope task writes before the SDK writer runs.
- [x] Keep GitHub repository/branch guardrails and a separate human approval gate on every file write.
- [x] Make directory scopes explicit with `/**`; plain allowed-path entries authorize exact files only.
- [x] Add tests for active-task missing/blocked states, exact file scope, directory scope and traversal rejection.
- [x] Inspect failed Master Agent CI run #37 (commit `ecba610`): missing direct `zod` dependency and two `unknown` input type errors were reported.
- [x] Add direct `zod` dependency and explicit validated-input narrowing to the task-registration and file-write tools.
- [ ] Re-run task-contract tests, TypeScript check and Eve build on the corrected latest branch head (`7e480a5`); no workflow run is associated with that head yet.
- [ ] Confirm the published package imports and override are accepted by the actual Eve build; no live runtime write test has run yet.
- [ ] Configure and authorize the Vercel Connect GitHub connector `github/qorvynt-master-agent`.
- [ ] Verify AI Gateway/model connection without committing secrets.
- [ ] Verify isolated sandbox execution and capture command exit codes/logs.
- [ ] Verify read-only GitHub inspection, then branch-limited writes in a disposable test branch.
- [ ] Verify CI status/log inspection and safe retry classification.
- [ ] Add independent diff/security review before draft PR readiness.
- [ ] Deploy to the cloud runtime and record deployment URL and runtime identity.
- [ ] Pass the complete end-to-end acceptance test in a disposable branch.

## First acceptance test

Given a deliberately small, non-sensitive documentation issue in a disposable test branch, the agent must inspect repository and CI state, propose bounded allowed paths and acceptance criteria, create an isolated `qorvynt-agent/*` branch, make one minimal change, run tests in a sandbox, preserve exact logs and exit status, open a draft PR, and report the PR URL and CI state. It must not merge.

## QORVYNT engineering backlog tracked by the agent

The verified baseline is in [BASELINE_AUDIT.md](BASELINE_AUDIT.md). The next major engineering task is extraction of the VM execution loop from `src/main.rs` into an independently buildable QVM library/runner. This is not yet implemented by the Master Agent.

- [ ] Map runtime dependencies before changing executor boundaries.
- [ ] Extract output/error interfaces and runtime value/stack accounting without behavior changes.
- [ ] Extract call frames, variable/global environments and builtin dispatch.
- [ ] Extract instruction execution loop and gas-meter adapter.
- [ ] Add standalone QVM library/runner that loads verified Bytecode v2 without source compiler.
- [ ] Preserve CLI, contract runtime and source-vs-bytecode behavior through regression tests.
- [ ] Complete compiler self-hosted bootstrap and bytecode v2 independent security review.

## Evidence discipline

- QORVYNT main commit audited: `5a05002883b3592c0c182030a901efbbdacb6c64`.
- QORVYNT CI run: [45424331002](https://github.com/vikash7644/zenvora-lang/actions/runs/45424331002), completed successfully for that commit.
- This CI run is not a build result for the Master Agent scaffold.
- Do not mark any runtime/deployment task complete without the exact tool output, run ID, logs or deployment URL.
