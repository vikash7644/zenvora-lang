import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  authorizeTaskPath,
  resolveGitHubWriteTarget,
  authorizeTaskWrite,
  authorizeWriteTarget,
  validateEngineeringTask,
  validateTaskClosure,
  validateTaskStart,
} from './task-contract.ts';

const validTask = {
  id: 'QOR-1001',
  objective: 'Add a bounded parser regression test',
  allowed_paths: ['tests/parser/**'],
  acceptance_criteria: ['A regression test covers the malformed input'],
  test_commands: ['cargo test parser'],
  risk: 'low',
  status: 'queued',
};

test('accepts a bounded task contract', () => {
  assert.deepEqual(validateEngineeringTask(validTask), []);
});

test('rejects path traversal, absolute paths and ambiguous path segments', () => {
  for (const path of ['../src/main.rs', '/tmp/evil', '.', 'tests//parser', 'tests\\parser']) {
    assert.ok(validateEngineeringTask({ ...validTask, allowed_paths: [path] }).length > 0, path);
  }
});

test('queued task registrations reject pre-filled execution evidence', () => {
  assert.ok(validateEngineeringTask({
    ...validTask,
    evidence: [{ kind: 'commit', reference: 'commit:abc123' }],
  }).some((error) => error.includes('queued tasks must not include execution evidence')));
});

test('task start only permits an active queued task', () => {
  assert.deepEqual(validateTaskStart(null), ['no active task exists']);
  assert.deepEqual(validateTaskStart(validTask), []);
  assert.ok(validateTaskStart({ ...validTask, status: 'running' }).length > 0);
});

test('task closure requires an active queued or running task and evidence for done', () => {
  assert.ok(validateTaskClosure(null, 'review').some((error) => error.includes('no active task')));
  assert.ok(validateTaskClosure({ ...validTask, status: 'blocked' }, 'review').length > 0);
  assert.ok(validateTaskClosure(validTask, 'done').some((error) => error.includes('done tasks require evidence')));
  assert.deepEqual(validateTaskClosure(validTask, 'done', [
    { kind: 'test_output', reference: 'workflow:123/job:456', result: 'passed' },
  ]), []);
  assert.deepEqual(validateTaskClosure(validTask, 'review'), []);
  assert.deepEqual(validateTaskClosure({ ...validTask, status: 'running' }, 'review'), []);
});

test('done tasks require evidence', () => {
  assert.ok(validateEngineeringTask({ ...validTask, status: 'done' }).some((error) => error.includes('evidence')));
  assert.deepEqual(validateEngineeringTask({
    ...validTask,
    status: 'done',
    evidence: [{ kind: 'test_output', reference: 'workflow:123/job:456' }],
  }), []);
});

test('rejects unknown nested evidence fields and malformed evidence results', () => {
  assert.ok(validateEngineeringTask({
    ...validTask,
    evidence: [{ kind: 'test_output', reference: 'run:1', secret: 'unexpected' }],
  }).some((error) => error.includes('evidence')));
  assert.ok(validateEngineeringTask({
    ...validTask,
    evidence: [{ kind: 'test_output', reference: 'run:1', result: 42 }],
  }).some((error) => error.includes('evidence')));
});

test('rejects unknown top-level task properties', () => {
  assert.ok(validateEngineeringTask({ ...validTask, extra: true }).some((error) => error.includes('unexpected task property')));
});

test('resolves omitted owner and repo to the locked QORVYNT repository', () => {
  assert.deepEqual(resolveGitHubWriteTarget({
    branch: 'qorvynt-agent/parser-fix',
    path: 'src/parser.rs',
  }), {
    owner: 'vikash7644',
    repo: 'zenvora-lang',
    repository: 'vikash7644/zenvora-lang',
    branch: 'qorvynt-agent/parser-fix',
    filePath: 'src/parser.rs',
  });
  assert.equal(resolveGitHubWriteTarget({ branch: 'qorvynt-agent/fix' }) , null);
  assert.equal(resolveGitHubWriteTarget({ owner: '', branch: 'qorvynt-agent/fix', path: 'src/lib.rs' }), null);
  assert.equal(resolveGitHubWriteTarget({ owner: 42, branch: 'qorvynt-agent/fix', path: 'src/lib.rs' }), null);
});

test('write authorization requires exact repository and agent branch prefix', () => {
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'qorvynt-agent/parser-fix'), true);
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'main'), false);
  assert.equal(authorizeWriteTarget('other/repo', 'qorvynt-agent/parser-fix'), false);
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'qorvynt-agent/../main'), false);
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'qorvynt-agent/'), false);
  for (const unsafe of [
    'qorvynt-agent//nested',
    'qorvynt-agent/nested/',
    'qorvynt-agent/./nested',
    'qorvynt-agent/nested/../main',
    'qorvynt-agent/nested\\\\evil',
    'qorvynt-agent/nested name',
    'qorvynt-agent/nested/.lock',
    'qorvynt-agent/nested/@{bad}',
  ]) {
    assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', unsafe), false, unsafe);
  }
  assert.equal(authorizeWriteTarget('vikash7644/zenvora-lang', 'qorvynt-agent/parser/fix-1'), true);
});

test('task paths are limited to explicit file or directory scopes', () => {
  assert.equal(authorizeTaskPath('tests/parser/cases.rs', ['tests/parser/**']), true);
  assert.equal(authorizeTaskPath('src/main.rs', ['tests/parser/**']), false);
  assert.equal(authorizeTaskPath('../secrets', ['.']), false);
  assert.equal(authorizeTaskPath('tests/parser.rs', ['tests/parser/**']), false);
  assert.equal(authorizeTaskPath('tests/parser/cases.rs', ['../tests']), false);
  assert.equal(authorizeTaskPath('tests/parser/cases.rs', [42]), false);
  assert.equal(authorizeTaskPath('tests/parser/cases.rs', ['tests/parser']), false, 'plain entries authorize exact files only');
  assert.equal(authorizeTaskPath('tests/parser', ['tests/parser']), true, 'exact file path remains allowed');
  assert.equal(authorizeTaskPath('tests/parser/cases.rs', ['tests/parser/**/../secrets']), false);
});

test('active task authorization denies missing, non-queued and out-of-scope writes', () => {
  assert.equal(authorizeTaskWrite(null, 'tests/parser/cases.rs'), false);
  assert.equal(authorizeTaskWrite({ ...validTask, status: 'blocked' }, 'tests/parser/cases.rs'), false);
  assert.equal(authorizeTaskWrite(validTask, 'src/main.rs'), false);
  assert.equal(authorizeTaskWrite(validTask, 'tests/parser/cases.rs'), true);
  assert.equal(authorizeTaskWrite({ ...validTask, status: 'running' }, 'tests/parser/cases.rs'), true);
  assert.equal(authorizeTaskWrite(validTask, '../secrets'), false);
});


test('JSON Schema and runtime contract agree on non-empty acceptance criteria', () => {
  const schema = JSON.parse(readFileSync(new URL('../schemas/engineering-task.schema.json', import.meta.url), 'utf8'));
  assert.equal(schema.properties.acceptance_criteria.minItems, 1);
  assert.equal(schema.properties.acceptance_criteria.items.minLength, 1);
  assert.deepEqual(validateEngineeringTask({
    ...validTask,
    acceptance_criteria: ['x'],
  }), []);
  assert.ok(validateEngineeringTask({
    ...validTask,
    acceptance_criteria: ['   '],
  }).length > 0);
});
