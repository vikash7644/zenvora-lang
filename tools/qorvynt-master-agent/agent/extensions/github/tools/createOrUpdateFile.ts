import { createOrUpdateFile } from '@github-tools/eve-extension/tools';
import { defineTool } from 'eve/tools';
import { activeTask } from '../../../lib/active-task.js';
import { authorizeTaskPath } from '../../../task-contract.js';

export default defineTool({
  ...createOrUpdateFile,
  description: 'Create or update a file only inside the currently approved QORVYNT task path scope. The repository and branch are additionally restricted by the GitHub extension guardrails, and each write requires human approval.',
  async execute(input, ctx) {
    const task = activeTask.get();
    if (!task || task.status !== 'queued') {
      throw new Error('GitHub write denied: no owner-approved active task exists in this session.');
    }
    if (!authorizeTaskPath(input.path, task.allowed_paths)) {
      throw new Error(`GitHub write denied: "${input.path}" is outside task ${task.id} allowed_paths.`);
    }
    return createOrUpdateFile.execute(input, ctx);
  },
});
