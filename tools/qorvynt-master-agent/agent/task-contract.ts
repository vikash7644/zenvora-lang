export type TaskRisk = 'low' | 'medium' | 'high' | 'critical';
export type TaskStatus = 'queued' | 'running' | 'blocked' | 'review' | 'done';
export type Specialist =
  | 'compiler'
  | 'qvm'
  | 'bytecode-security'
  | 'contracts-dao'
  | 'testing'
  | 'tooling-release';

export interface EngineeringTask {
  id: string;
  objective: string;
  rationale?: string;
  allowed_paths: string[];
  dependencies?: string[];
  acceptance_criteria: string[];
  test_commands: string[];
  risk: TaskRisk;
  specialist?: Specialist;
  status: TaskStatus;
  evidence?: Array<{
    kind: 'commit' | 'workflow_run' | 'job_log' | 'test_output' | 'pull_request' | 'review';
    reference: string;
    result?: string;
  }>;
}

const TASK_ID = /^QOR-[0-9]{4,}$/;
const TASK_BRANCH_PREFIX = 'qorvynt-agent/';
const EVIDENCE_KINDS = ['commit', 'workflow_run', 'job_log', 'test_output', 'pull_request', 'review'];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isNonEmptyString(value: unknown): value is string {
  return typeof value === 'string' && value.trim().length > 0;
}

function isSafeRepoPath(path: string): boolean {
  if (!path || path.startsWith('/') || path.includes('\\') || path.includes('\0')) return false;
  const segments = path.split('/');
  return segments.every((segment) => segment.length > 0 && segment !== '.' && segment !== '..');
}

/** Directory scopes must be explicit (`directory/**`); all other entries are exact files. */
function isSafeTaskScope(scope: string): boolean {
  return scope.endsWith('/**') ? isSafeRepoPath(scope.slice(0, -3)) : isSafeRepoPath(scope);
}

/** Validate untrusted task input before it is accepted into the work queue. */
export function validateEngineeringTask(input: unknown): string[] {
  if (!isRecord(input)) return ['task must be an object'];
  const errors: string[] = [];
  const allowedKeys = new Set([
    'id', 'objective', 'rationale', 'allowed_paths', 'dependencies',
    'acceptance_criteria', 'test_commands', 'risk', 'specialist', 'status', 'evidence',
  ]);
  for (const key of Object.keys(input)) {
    if (!allowedKeys.has(key)) errors.push(`unexpected task property: ${key}`);
  }

  if (typeof input.id !== 'string' || !TASK_ID.test(input.id)) errors.push('id must match QOR-####');
  if (typeof input.objective !== 'string' || input.objective.trim().length < 12 || input.objective.length > 500) {
    errors.push('objective must contain 12–500 characters');
  }
  if (input.rationale !== undefined && (typeof input.rationale !== 'string' || input.rationale.length > 1000)) {
    errors.push('rationale must be a string of at most 1000 characters');
  }
  if (!Array.isArray(input.allowed_paths) || input.allowed_paths.length === 0) {
    errors.push('allowed_paths must contain at least one path');
  } else {
    const seen = new Set<string>();
    for (const path of input.allowed_paths) {
      if (typeof path !== 'string' || !isSafeTaskScope(path)) errors.push('allowed_paths contains an unsafe repository path');
      else if (seen.has(path)) errors.push(`allowed_paths contains duplicate path: ${path}`);
      else seen.add(path);
    }
  }
  if (!Array.isArray(input.acceptance_criteria) || input.acceptance_criteria.length === 0 ||
      !input.acceptance_criteria.every((item) => isNonEmptyString(item))) {
    errors.push('acceptance_criteria must contain non-empty strings');
  }
  if (!Array.isArray(input.test_commands) || input.test_commands.length === 0 ||
      !input.test_commands.every((item) => isNonEmptyString(item))) {
    errors.push('test_commands must contain non-empty strings');
  }
  if (!['low', 'medium', 'high', 'critical'].includes(String(input.risk))) errors.push('risk is invalid');
  if (!['queued', 'running', 'blocked', 'review', 'done'].includes(String(input.status))) errors.push('status is invalid');
  if (input.specialist !== undefined &&
      !['compiler', 'qvm', 'bytecode-security', 'contracts-dao', 'testing', 'tooling-release'].includes(String(input.specialist))) {
    errors.push('specialist is invalid');
  }
  if (input.dependencies !== undefined &&
      (!Array.isArray(input.dependencies) || !input.dependencies.every((item) => typeof item === 'string' && TASK_ID.test(item)))) {
    errors.push('dependencies must contain valid task IDs');
  }
  if (input.status === 'queued' && input.evidence !== undefined) {
    errors.push('new queued tasks must not include execution evidence');
  }
  if (input.status === 'done' && (!Array.isArray(input.evidence) || input.evidence.length === 0)) {
    errors.push('done tasks require evidence');
  }
  if (input.evidence !== undefined) {
    if (!Array.isArray(input.evidence) || !input.evidence.every((item) => {
      if (!isRecord(item)) return false;
      const keys = Object.keys(item);
      return keys.every((key) => ['kind', 'reference', 'result'].includes(key)) &&
        EVIDENCE_KINDS.includes(String(item.kind)) &&
        isNonEmptyString(item.reference) &&
        (item.result === undefined || typeof item.result === 'string');
    })) {
      errors.push('evidence entries require only supported fields, a supported kind and a non-empty reference');
    }
  }
  return errors;
}

export interface GitHubWriteTarget {
  owner: string;
  repo: string;
  repository: string;
  branch: string;
  filePath: string;
}

/**
 * Resolve optional repository fields to the locked project defaults.
 * Explicit empty or non-string values are rejected rather than silently defaulted.
 * Branch and path are always required from the caller.
 */
export function resolveGitHubWriteTarget(input: unknown): GitHubWriteTarget | null {
  if (!isRecord(input)) return null;
  const owner = input.owner === undefined ? 'vikash7644' : input.owner;
  const repo = input.repo === undefined ? 'zenvora-lang' : input.repo;
  const branch = input.branch;
  const filePath = input.path;
  if (!isNonEmptyString(owner) || !isNonEmptyString(repo) ||
      !isNonEmptyString(branch) || !isNonEmptyString(filePath)) return null;
  return { owner, repo, repository: `${owner}/${repo}`, branch, filePath };
}


export type TaskClosureStatus = 'review' | 'done' | 'blocked';

/** Validate an owner-approved task closure before its session scope is cleared. */
export function validateTaskClosure(
  task: EngineeringTask | null,
  status: TaskClosureStatus,
  evidence?: EngineeringTask['evidence'],
): string[] {
  if (task === null) return ['no active task exists'];
  if (task.status !== 'queued' && task.status !== 'running') return [`task ${task.id} is not in a closable state`];
  return validateEngineeringTask({
    ...task,
    status,
    ...(evidence === undefined ? {} : { evidence }),
  });
}

/** Both repository identity and branch prefix must pass before a write is attempted. */
export function authorizeWriteTarget(repository: string, branch: string, allowedRepositories: readonly string[] = ['vikash7644/zenvora-lang']): boolean {
  if (!allowedRepositories.includes(repository) || !branch.startsWith(TASK_BRANCH_PREFIX)) return false;
  const suffix = branch.slice(TASK_BRANCH_PREFIX.length);
  if (!suffix || suffix.startsWith('/') || suffix.endsWith('/') || suffix.includes('//')) return false;
  // Restrict agent branches to portable Git ref characters and safe path segments.
  return /^[A-Za-z0-9][A-Za-z0-9._/-]*$/.test(suffix) &&
    suffix.split('/').every((segment) =>
      segment.length > 0 &&
      segment !== '.' &&
      segment !== '..' &&
      !segment.endsWith('.') &&
      !segment.endsWith('.lock')
    ) &&
    !suffix.includes('..') &&
    !suffix.includes('@{');
}

/** A task path must be explicitly allowed by an exact path or directory entry. */
export function authorizeTaskPath(path: string, allowedPaths: readonly string[]): boolean {
  if (!isSafeRepoPath(path) || !Array.isArray(allowedPaths)) return false;
  return allowedPaths.some((allowed) =>
    typeof allowed === 'string' && isSafeTaskScope(allowed) &&
    (path === allowed || (allowed.endsWith('/**') && path.startsWith(`${allowed.slice(0, -3)}/`))),
  );
}

/** Only an approved queued task can transition to running. */
export function validateTaskStart(task: EngineeringTask | null): string[] {
  if (task === null) return ['no active task exists'];
  if (task.status !== 'queued') return [`task ${task.id} cannot start from status ${task.status}`];
  return [];
}

/** Deny file writes unless an approved queued or running task explicitly covers the target path. */
export function authorizeTaskWrite(task: EngineeringTask | null, path: string): boolean {
  return task !== null && (task.status === 'queued' || task.status === 'running') && authorizeTaskPath(path, task.allowed_paths);
}
