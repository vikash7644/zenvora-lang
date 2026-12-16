import { defineTool } from 'eve/tools';
import { always } from 'eve/tools/approval';
import { z } from 'zod';
import { activeTask } from '../lib/active-task.js';
import { validateEngineeringTask, type EngineeringTask } from '../task-contract.js';

const taskSchema = z.object({
  id: z.string(),
  objective: z.string(),
  rationale: z.string().optional(),
  allowed_paths: z.array(z.string()),
  dependencies: z.array(z.string()).optional(),
  acceptance_criteria: z.array(z.string()),
  test_commands: z.array(z.string()),
  risk: z.enum(['low', 'medium', 'high', 'critical']),
  specialist: z.enum(['compiler', 'qvm', 'bytecode-security', 'contracts-dao', 'testing', 'tooling-release']).optional(),
  status: z.literal('queued'),
  evidence: z.array(z.object({
    kind: z.enum(['commit', 'workflow_run', 'job_log', 'test_output', 'pull_request', 'review']),
    reference: z.string(),
    result: z.string().optional(),
  }).strict()).optional(),
}).strict();

export default defineTool({
  description: 'Register the exact engineering task and allowed repository paths. This always requires owner approval; approval activates the task scope for GitHub writes in this session.',
  inputSchema: taskSchema,
  approval: always(),
  async execute(input) {
    const errors = validateEngineeringTask(input);
    if (errors.length) throw new Error(`Task contract rejected: ${errors.join('; ')}`);
    const approvedTask = input as EngineeringTask;
    activeTask.update(() => approvedTask);
    return {
      registered: true,
      taskId: approvedTask.id,
      allowedPaths: approvedTask.allowed_paths,
      note: 'Task scope is active for this session. GitHub write calls still require their separate approval.',
    };
  },
});
