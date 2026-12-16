import { connectGithubToken } from '@github-tools/sdk/connect';
import { createOrUpdateFile } from '@github-tools/sdk/eve';
import { defineTool } from 'eve/tools';
import { always } from 'eve/tools/approval';
import { activeTask } from '../lib/active-task.js';
import {
  authorizeTaskWrite,
  authorizeWriteTarget,
  resolveGitHubWriteTarget,
} from '../task-contract.js';

const githubFileWriter = createOrUpdateFile({
  token: connectGithubToken('github/qorvynt-master-agent', {
    include: ['createOrUpdateFile'],
  }),
  context: { owner: 'vikash7644', repo: 'zenvora-lang' },
  guardrails: {
    repositories: ['vikash7644/zenvora-lang'],
    branches: ['qorvynt-agent/*'],
  },
  // The outer Eve tool owns the single human-approval gate.
  requireApproval: false,
});

export default defineTool({
  ...githubFileWriter,
  description: 'Create or update a file only inside the currently owner-approved QORVYNT task path scope. Repository and branch are also guarded, and each write requires human approval.',
  approval: always(),
  async execute(input, ctx) {
    const task = activeTask.get();
    const target = resolveGitHubWriteTarget(input);

    if (!task || !target ||
        !authorizeWriteTarget(target.repository, target.branch) ||
        !authorizeTaskWrite(task, target.filePath)) {
      throw new Error(!task
        ? 'GitHub write denied: no owner-approved active task exists in this session.'
        : !target || !authorizeWriteTarget(target.repository, target.branch)
          ? 'GitHub write denied: repository or branch is outside the approved QORVYNT agent scope, or required branch/path fields are missing.'
          : `GitHub write denied: "${target.filePath}" is outside task ${task.id} allowed_paths or the task is not active (queued/running).`);
    }

    // Supply locked defaults to the SDK as well as to the outer authorization check.
    const normalizedInput = {
      ...(typeof input === 'object' && input !== null ? input : {}),
      owner: target.owner,
      repo: target.repo,
    };
    return githubFileWriter.execute(normalizedInput, ctx);
  },
});
