import { defineState } from 'eve/context';
import type { EngineeringTask } from '../task-contract.js';

/** The task explicitly approved for writes in this session. */
export const activeTask = defineState<EngineeringTask | null>(
  'qorvynt-master-agent.active-task',
  () => null,
);
