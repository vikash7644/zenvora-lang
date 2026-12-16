import { connectGithubToken } from '@github-tools/sdk/connect';
import { createOrUpdateFile } from '@github-tools/sdk/eve';
import { defineTool } from 'eve/tools';
import { always } from 'eve/tools/approval';
import { activeTask } from '../lib/active-task.js';
import { authorizeTaskWrite } from '../task-contract.js';

const githubFileWriter = createOrUpdateFile({
  token: connectGithubToken('github/qorvynt-master-agent', {
    include: ['createOrUpdateFile'],
  }),
  context: { owner: 'vikash7644', repo: 'zenvora-lang' },
  guardrails: {
    repositories: ['vikash7644/zenvora-lang'],
    branches: ['qorvynt-agent/*'],
  },
  requireApproval: true,
});

export default defineTool({
  ...githubFileWriter,
  description: 'Create or update a file only inside the currently owner-approved QORVYNT task path scope. Repository and branch are also guarded, and each write requires human approval.',
  approval: always(),
  async execute(input, ctx) {
    const task = activeTask.get();
    const filePath = typeof input === 'object' && input !== null && 'path' in input && typeof input.path === 'string'
      ? input.path
      : null;
    if (!filePath || !authorizeTaskWrite(task, filePath)) {
      throw new Error(task
        ? `GitHub write denied: "${filePath ?? 'missing path'}" is outside task ${task.id} allowed_paths or the task is not queued.`
        : 'GitHub write denied: no owner-approved active task exists in this session.');
    }
    return githubFileWriter.execute(input, ctx);
  },
});
