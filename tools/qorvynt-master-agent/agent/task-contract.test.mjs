import test from 'node:test';
import assert from 'node:assert/strict';
import {
  authorizeTaskPath,
  authorizeWriteTarget,
  validateEngineeringTask,
} from './task-contract.ts';

const validTask = {
  id: 'QOR-1001',
  objective: 'Add a bounded parser regression test',
  allowed_paths: ['tests/parser'],
  acceptance_criteria: ['A regression test covers the malformed input'],
  test_commands: ['cargo test parser'],
  risk: 'low',
  status: 'queued',
};

test('accepts a bounded task contract', () => {
  assert.deepEqual(validateEngineeringTask(validTask), []);
});

test('rejects path traversal and absolute paths', () => {
  assert.ok(validateEngineeringTask({ ...validTask, allowed_paths: ['../src/main.rs'] }).length > 0);
  assert.ok(validateEngineeringTask({ ...validTask, allowed_paths: ['/tmp/evil'] }).length > 0);
});

test('done tasks require evidence', () => {
  assert.ok(validateEngineeringTask({ ...validTask, status: 'done' }).some((error) => error.includes('evidence')));
  assert.deepEqual(validateEngineeringTask({
    ...validTask,
    status: 'done',
    evidence: [{ kind: 'test_output', reference: 'workflow:123/job:456' }],
  }), []);
});

test('write authorization requires exact repository and agent branch prefix', () => {
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'qorvynt-agent/parser-fix'), true);
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'main'), false);
  assert.equal(authorizeWriteTarget('other/repo', 'qorvynt-agent/parser-fix'), false);
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'qorvynt-agent/../main'), false);
});

test('task paths are limited to explicit file or directory scopes', () => {
  assert.equal(authorizeTaskPath('tests/parser/cases.rs', ['tests/parser']), true);
  assert.equal(authorizeTaskPath('src/main.rs', ['tests/parser']), false);
  assert.equal(authorizeTaskPath('../secrets', ['.']), false);
});
