# Branch and path safety policy

## Branch names are not directories

The pattern `qorvynt-agent/*` is a Git branch-name wildcard. It means a branch whose name starts with `qorvynt-agent/`, such as:

- `qorvynt-agent/parser-diagnostics`
- `qorvynt-agent/qvm-runtime`
- `qorvynt-agent/security-tests`

It does **not** identify a repository folder and must not be used as a filesystem glob.

## Write boundary

The GitHub extension is scoped to repository `vikash7644/zenvora-lang` and permits agent-created implementation branches only under `qorvynt-agent/*`. The bootstrap branch `qorvynt-master-agent/bootstrap` is reserved for building the agent itself.

Before any write:
1. Confirm the target repository is exactly `vikash7644/zenvora-lang`.
2. Confirm the target branch starts with `qorvynt-agent/`.
3. Confirm every changed file is inside the task's explicit `allowed_paths`.
4. Fetch the current file/blob SHA immediately before updating it.
5. Never write to `main`, another user's branch, or an unapproved path.
6. Open draft PRs only; never merge.

A branch-name prefix is not a substitute for path authorization. Both branch scope and per-task file scope must pass.

## Runtime limitation

These checks are policy requirements, not proof that the live Eve runtime has enforced them. The GitHub extension's configured guardrails must be exercised with an authorized connector and a disposable test branch before autonomous writes are enabled.
