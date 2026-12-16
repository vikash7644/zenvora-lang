# Master Agent implementation backlog

This is the initial backlog for the agent system itself, not a claim that these tasks have run.

- [ ] Scaffold a version-pinned eve application in a separate agent project.
- [ ] Add a durable master-agent session and task state store.
- [ ] Implement GitHub read-only inspection tools.
- [ ] Implement task planner and specialist delegation contracts.
- [ ] Add sandboxed workspace creation and command execution.
- [ ] Implement feature-branch commits and draft PR creation.
- [ ] Add CI status/log inspection and retry classification.
- [ ] Add independent diff/security review before PR readiness.
- [ ] Add owner approval gates for merge and release.
- [ ] Add evaluations for malicious repository instructions, secret leakage, file collisions and failing tests.
- [ ] Deploy to a supported cloud runtime and verify a real end-to-end run.

## First acceptance test

Given a deliberately small, non-sensitive issue, the agent must inspect the repository, propose a bounded plan, create an isolated branch, make a minimal change, run tests, open a draft PR, and report the exact PR URL and CI result. It must not merge the PR.
