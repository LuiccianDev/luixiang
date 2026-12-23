import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import {
  buildTauriInvocation,
  parseTauriArgs,
  resolveMcpBuildPlan,
  verifyMcpBinaryExists,
} from './run-tauri.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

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
  const customTarget = path.resolve('/repo/rust-windows', '/tmp/custom-target');
  assert.equal(
    plan.expectedBinaryPath,
    path.join(customTarget, 'x86_64-pc-windows-msvc', 'release', 'luixiang-mcp.exe')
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

test('buildTauriInvocation runs Node directly with shell:false and no cmd.exe', () => {
  const inv = buildTauriInvocation(['build', '--bundles', 'msi'], {
    rootDir: '/repo',
    execPath: '/node/node',
  });
  assert.equal(inv.command, '/node/node');
  assert.equal(inv.options.shell, false);
  assert.equal(
    inv.args[0],
    path.join('/repo', 'node_modules', '@tauri-apps', 'cli', 'tauri.js')
  );
  assert.deepEqual(inv.args.slice(1), ['build', '--bundles', 'msi']);

  const src = fs.readFileSync(path.join(__dirname, 'run-tauri.mjs'), 'utf8');
  assert.equal(src.includes('ComSpec'), false);
  assert.equal(src.includes('cmd.exe'), false);
  assert.equal(src.includes('shell: true'), false);
});
