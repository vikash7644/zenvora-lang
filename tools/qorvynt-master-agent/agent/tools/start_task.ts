import { defineTool } from 'eve/tools';
import { always } from 'eve/tools/approval';
import { z } from 'zod';
import { activeTask } from '../lib/active-task.js';
import { validateTaskStart } from '../task-contract.js';

export default defineTool({
  description: 'Start the currently owner-approved queued task. This always requires human approval and changes its status to running.',
  inputSchema: z.object({}).strict(),
  approval: always(),
  async execute() {
    const task = activeTask.get();
    const errors = validateTaskStart(task);
    if (errors.length) throw new Error(`Task start rejected: ${errors.join('; ')}`);

    activeTask.update((current) => current === null ? null : { ...current, status: 'running' });
    return {
      started: true,
      taskId: task!.id,
      status: 'running',
      allowedPaths: task!.allowed_paths,
    };
  },
});
