import { defineTool } from 'eve/tools';
import { always } from 'eve/tools/approval';
import { z } from 'zod';
import { activeTask } from '../lib/active-task.js';
import { validateTaskClosure, type TaskClosureStatus } from '../task-contract.js';

const closureSchema = z.object({
  status: z.enum(['review', 'done', 'blocked']),
  evidence: z.array(z.object({
    kind: z.enum(['commit', 'workflow_run', 'job_log', 'test_output', 'pull_request', 'review']),
    reference: z.string().trim().min(1),
    result: z.string().optional(),
  }).strict()).optional(),
}).strict();

export default defineTool({
  description: 'Close the current owner-approved queued or running task as review, done, or blocked. Closing always requires human approval and clears the active write scope; done requires evidence.',
  inputSchema: closureSchema,
  approval: always(),
  async execute(input) {
    const task = activeTask.get();
    const errors = validateTaskClosure(task, input.status as TaskClosureStatus, input.evidence);
    if (errors.length) throw new Error(`Task closure rejected: ${errors.join('; ')}`);

    const closedTask = {
      ...task!,
      status: input.status,
      ...(input.evidence === undefined ? {} : { evidence: input.evidence }),
    };
    activeTask.update(() => null);

    return {
      closed: true,
      taskId: closedTask.id,
      finalStatus: closedTask.status,
      evidence: closedTask.evidence ?? [],
      activeWriteScopeCleared: true,
    };
  },
});
