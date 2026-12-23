import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import os from 'node:os';
import test from 'node:test';
import { resolveExitCode } from './process-exit.mjs';

test('resolveExitCode preserves numeric exit statuses including 0 and non-zero', () => {
  assert.equal(resolveExitCode({ status: 0, signal: null }), 0);
  assert.equal(resolveExitCode({ status: 1, signal: null }), 1);
  assert.equal(resolveExitCode({ status: 42, signal: null }), 42);
});

test('resolveExitCode maps signal-terminated null status to 128 + signal number', () => {
  assert.equal(
    resolveExitCode({ status: null, signal: 'SIGTERM' }),
    128 + os.constants.signals.SIGTERM
  );
  assert.equal(
    resolveExitCode({ status: null, signal: 'SIGKILL' }),
    128 + os.constants.signals.SIGKILL
  );
  assert.equal(
    resolveExitCode({ status: null, signal: 'SIGINT' }),
    128 + os.constants.signals.SIGINT
  );
});

test('resolveExitCode falls back to 1 when status is null and signal is unknown or missing', () => {
  assert.equal(resolveExitCode({ status: null, signal: 'SIGUNKNOWN' }), 1);
  assert.equal(resolveExitCode({ status: null, signal: 'toString' }), 1);
  assert.equal(resolveExitCode({ status: null, signal: null }), 1);
  assert.equal(resolveExitCode({ status: null }), 1);
  assert.equal(resolveExitCode(null), 1);
  assert.equal(resolveExitCode(undefined), 1);
});

test('resolveExitCode returns non-zero for a real child process terminated by SIGTERM', () => {
  const child = spawnSync(
    process.execPath,
    ['-e', 'process.kill(process.pid, "SIGTERM")'],
    { stdio: 'ignore' }
  );
  if (process.platform === 'win32') {
    // Windows terminates self-signaled Node processes with exit status 1 rather than a POSIX signal.
    assert.ok(resolveExitCode(child) !== 0);
  } else {
    assert.equal(child.status, null);
    assert.equal(child.signal, 'SIGTERM');
    assert.equal(resolveExitCode(child), 128 + os.constants.signals.SIGTERM);
  }
});
