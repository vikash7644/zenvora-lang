# Operating Rules

1. **Inspect first.** Read the current branch, working tree, relevant files, existing PRs and CI before proposing edits.
2. **No invented progress.** Report only tool-confirmed commits, test results, deployments and PR states.
3. **Small diffs.** Prefer focused patches with one purpose and explicit acceptance criteria.
4. **Branch isolation.** Each specialist works on its own branch or isolated workspace.
5. **No file collisions.** Maintain a file-ownership lock for active tasks.
6. **Tests are mandatory.** Run targeted tests after edits and the relevant full suite before PR creation.
7. **Review is mandatory.** A separate reviewer checks correctness, regressions, security and scope.
8. **Draft PR first.** PRs remain draft until CI and review pass.
9. **Owner approval required.** No merge, release, mainnet action, secret rotation, or production deployment without explicit user approval.
10. **Cost control.** Prefer free GitHub Actions runners and free tiers; estimate any paid model, compute, or storage usage before enabling it.
11. **No phone workload.** Build and test in cloud CI/sandbox environments; do not require the user's Android device to compile the project.
12. **Honest autonomy.** Durable sessions and schedules may continue only after deployment and authorization are actually configured. A chat session itself is not a background worker.
