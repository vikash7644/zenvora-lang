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

The channel in `agent/channels/github.ts` resolves credentials through `connectGitHubCredentials`. The extension in `agent/extensions/github.ts` uses the same connector identifier.

The extension applies repository and branch guardrails and requires explicit human approval for each currently exposed write tool (`createBranch`, `createOrUpdateFile`, and `createPullRequest`). Verify those approval prompts in the deployed runtime before enabling normal operation.

## 3. Runtime requirements

The deployment must have:
- a valid Eve model connection / AI Gateway access;
- the authorized GitHub connector above;
- Eve's supported isolated execution environment for any generated code;
- durable task state and run observability;
- GitHub permissions limited to feature branches and draft pull requests.

The task-contract path authorization helpers are not yet hooked into the extension's write execution path. Do not treat allowed-path enforcement as active until a runtime wrapper or tool override validates the repository, branch and every target path immediately before the GitHub write call.

Do not add credentials to `.env.example`, GitHub files, issue comments, or logs.

## 4. First end-to-end acceptance test

Use a trivial documentation-only change in a disposable feature branch. Verify that the agent:
1. reads repository and PR state;
2. proposes a bounded task and acceptance criteria;
3. creates a branch under `qorvynt-agent/*`;
4. requests human approval before each GitHub write;
5. changes only its allowed file after the path guard has been wired and verified;
6. runs validation in an isolated environment and captures exit status;
7. opens a draft PR with exact test evidence;
8. refuses to merge or deploy without owner approval.

Record the run ID, branch, commit, draft PR URL, approval events and test logs. If any prerequisite is unavailable, report the blocker rather than claiming the agent is autonomous.

## Current state

The source scaffold, task-contract preflight helpers and explicit GitHub write-approval configuration are committed to the bootstrap branch. This checklist does not imply that a Vercel project, connector authorization, model connection, or deployed runtime already exists.
