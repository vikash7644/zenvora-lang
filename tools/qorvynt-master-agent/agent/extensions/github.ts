import githubExtension from '@github-tools/eve-extension';

export default githubExtension({
  connector: 'github/qorvynt-master-agent',
  context: {
    owner: 'vikash7644',
    repo: 'zenvora-lang',
  },
  include: [
    'getIssueContext',
    'getFileContent',
    'searchCode',
    'listPullRequests',
    'createBranch',
    'createOrUpdateFile',
    'createPullRequest',
  ],
  // Keep every GitHub write behind an explicit human approval.
  // Repository/branch guardrails are enforced by the extension itself.
  requireApproval: {
    createBranch: true,
    createOrUpdateFile: true,
    createPullRequest: true,
  },
  guardrails: {
    repositories: ['vikash7644/zenvora-lang'],
    branches: ['qorvynt-agent/*'],
  },
});
