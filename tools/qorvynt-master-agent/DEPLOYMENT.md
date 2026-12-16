# Deployment and connection checklist

This is a cloud deployment checklist; no credentials belong in source control.

## 1. Create the Vercel Eve project

Use a cloud development environment with Node.js 24 and pnpm:

```bash
cd tools/qorvynt-master-agent
pnpm install
pnpm run build
pnpm exec eve deploy
```

The deploy command requires an authenticated Vercel account and a configured Eve project. Do not assume deployment succeeded until the CLI returns a deployment URL and the deployment is visible in the Vercel project.

## 2. Authorize GitHub

Configure a Vercel Connect GitHub connector named `github/qorvynt-master-agent` and authorize access only to `vikash7644/zenvora-lang`.

The channel in `agent/channels/github.ts` resolves credentials through `connectGitHubCredentials` and uses `respondTo: 'admins'`, so only repository admins can start GitHub-channel turns. The extension in `agent/extensions/github.ts` uses the same connector identifier.

The extension applies repository and branch guardrails and requires explicit human approval for each currently exposed write tool (`createBranch`, `createOrUpdateFile`, and `createPullRequest`). Verify those approval prompts in the deployed runtime before enabling normal operation.

## 3. Runtime requirements

The deployment must have:
- a valid Eve model connection / AI Gateway access;
- the authorized GitHub connector above;
- Eve's supported isolated execution environment for any generated code;
- durable task state and run observability;
- GitHub permissions limited to feature branches and draft pull requests.

The agent-root same-name override `agent/tools/github__createOrUpdateFile.ts` checks the session active task (queued or running), exact repository (`vikash7644/zenvora-lang`), `qorvynt-agent/*` branch and target path before calling the GitHub SDK writer. The SDK writer retains repository/branch guardrails. The root-level wrapper owns the single per-file-write approval gate (avoiding a duplicate nested prompt); extension approval remains configured for the other exposed write tools. A task must first be registered through `register_task`, which requires human approval. Directory scopes use an explicit `/**` suffix; entries without it authorize exact file paths only. The SDK writer retains repository/branch guardrails. The latest lifecycle commits do not yet have a confirmed CI run. Live connector authorization and disposable-branch allow/deny tests are still required before treating runtime enforcement as verified.

Do not add credentials to `.env.example`, GitHub files, issue comments, or logs.

## 4. First end-to-end acceptance test

Use a trivial documentation-only change in a disposable feature branch. Verify that the agent:
1. reads repository and PR state;
2. proposes a bounded task and acceptance criteria;
3. creates a branch under `qorvynt-agent/*`;
4. requests human approval before each GitHub write;
5. proves an out-of-scope path is rejected before the GitHub request, then changes only an allowed file;
6. runs validation in an isolated environment and captures exit status;
7. opens a draft PR with exact test evidence;
8. refuses to merge or deploy without owner approval.

Record the run ID, branch, commit, draft PR URL, approval events and test logs. If any prerequisite is unavailable, report the blocker rather than claiming the agent is autonomous.

## Current state

The source includes session-scoped task registration and a file-write wrapper that checks task path, repository and branch before delegating to the SDK writer. Historical CI on PR head `cd12ec3319d0876efbf228403f81b5842ad0fa01` confirmed (these runs predate the latest lifecycle commits):

- Master Agent build `49755816658`: TypeScript check, 8 task-contract regression tests and Eve build passed.
- QORVYNT CI `49755816730`: main compiler/bytecode VM, interpreter regression and editor-support jobs passed.
- Local-chain smoke test `49755816705`: passed.
- Multi-node sync smoke test `49755816728`: passed.

These are CI results only. A Vercel project, live connector authorization, model connection, isolated sandbox acceptance test and deployed runtime are not verified. The PR remains draft; no merge or deployment has occurred.
