import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';

import {
  parseTauriArgs,
  resolveMcpBuildPlan,
  verifyMcpBinaryExists,
} from './run-tauri.mjs';

test('build command compiles luixiang-mcp in release mode and expects release/luixiang-mcp.exe on Windows', () => {
  const plan = resolveMcpBuildPlan(['build', '--bundles', 'msi,nsis'], {
    platform: 'win32',
    rustDirPath: '/repo/rust-windows',
    cargoTargetDir: undefined,
  });

  assert.ok(plan);
  assert.equal(plan.release, true);
  assert.deepEqual(plan.cargoArgs, ['build', '--release', '--bin', 'luixiang-mcp']);
  assert.equal(
    plan.expectedBinaryPath,
    path.join('/repo/rust-windows', 'target', 'release', 'luixiang-mcp.exe')
  );
});

test('build --debug compiles luixiang-mcp in debug mode and expects debug/luixiang-mcp.exe on Windows', () => {
  const plan = resolveMcpBuildPlan(['build', '--debug', '--bundles', 'nsis'], {
    platform: 'win32',
    rustDirPath: '/repo/rust-windows',
    cargoTargetDir: undefined,
  });

  assert.ok(plan);
  assert.equal(plan.release, false);
  assert.deepEqual(plan.cargoArgs, ['build', '--bin', 'luixiang-mcp']);
  assert.equal(
    plan.expectedBinaryPath,
    path.join('/repo/rust-windows', 'target', 'debug', 'luixiang-mcp.exe')
  );
});

test('dev command compiles luixiang-mcp in debug mode', () => {
  const plan = resolveMcpBuildPlan(['dev'], {
    platform: 'win32',
    rustDirPath: '/repo/rust-windows',
    cargoTargetDir: undefined,
  });

  assert.ok(plan);
  assert.equal(plan.release, false);
  assert.deepEqual(plan.cargoArgs, ['build', '--bin', 'luixiang-mcp']);
  assert.equal(
    plan.expectedBinaryPath,
    path.join('/repo/rust-windows', 'target', 'debug', 'luixiang-mcp.exe')
  );
});

test('build forwards --target and respects CARGO_TARGET_DIR', () => {
  const plan = resolveMcpBuildPlan(
    ['build', '--target', 'x86_64-pc-windows-msvc', '--bundles', 'msi'],
    {
      platform: 'linux',
      rustDirPath: '/repo/rust-windows',
      cargoTargetDir: '/tmp/custom-target',
    }
  );

  assert.ok(plan);
  assert.equal(plan.release, true);
  assert.deepEqual(plan.cargoArgs, [
    'build',
    '--release',
    '--target',
    'x86_64-pc-windows-msvc',
    '--bin',
    'luixiang-mcp',
  ]);
  assert.equal(
    plan.expectedBinaryPath,
    path.join('/tmp/custom-target', 'x86_64-pc-windows-msvc', 'release', 'luixiang-mcp.exe')
  );
});

test('parseTauriArgs handles --target= and -d flags', () => {
  assert.deepEqual(parseTauriArgs(['build', '-d', '--target=x86_64-pc-windows-msvc']), {
    command: 'build',
    isDebug: true,
    targetTriple: 'x86_64-pc-windows-msvc',
  });
});

test('non-dev/non-build tauri subcommands skip MCP helper compilation', () => {
  assert.equal(resolveMcpBuildPlan(['info']), null);
});

test('verifyMcpBinaryExists fails fast when luixiang-mcp.exe is missing', () => {
  assert.throws(
    () => verifyMcpBinaryExists('/repo/rust-windows/target/release/luixiang-mcp.exe', () => false),
    /Expected MCP helper binary was not found before Tauri packaging/
  );
  assert.doesNotThrow(() =>
    verifyMcpBinaryExists('/repo/rust-windows/target/release/luixiang-mcp.exe', () => true)
  );
});
