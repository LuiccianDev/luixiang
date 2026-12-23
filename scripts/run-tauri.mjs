import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { resolveExitCode } from './process-exit.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');
const rustDir = path.join(repoRoot, 'rust-windows');

export function parseTauriArgs(args) {
  const command = args[0] ?? '';
  let isDebug = false;
  let targetTriple = null;

  for (let i = 1; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === '--debug' || arg === '-d') {
      isDebug = true;
    } else if (arg === '--target' || arg === '-t') {
      if (i + 1 < args.length) {
        targetTriple = args[i + 1];
        i += 1;
      }
    } else if (arg.startsWith('--target=')) {
      targetTriple = arg.slice('--target='.length) || null;
    }
  }

  return { command, isDebug, targetTriple };
}

export function resolveMcpBuildPlan(
  args,
  {
    platform = process.platform,
    rustDirPath = rustDir,
    cargoTargetDir = process.env.CARGO_TARGET_DIR,
  } = {}
) {
  const { command, isDebug, targetTriple } = parseTauriArgs(args);
  if (command !== 'dev' && command !== 'build') {
    return null;
  }

  const release = command === 'build' && !isDebug;
  const cargoArgs = ['build'];
  if (release) {
    cargoArgs.push('--release');
  }
  if (targetTriple) {
    cargoArgs.push('--target', targetTriple);
  }
  cargoArgs.push('--bin', 'luixiang-mcp');

  const profileDir = release ? 'release' : 'debug';
  const targetBaseDir = cargoTargetDir
    ? path.resolve(rustDirPath, cargoTargetDir)
    : path.join(rustDirPath, 'target');
  const isWindowsTarget = targetTriple
    ? targetTriple.includes('windows')
    : platform === 'win32';
  const binFileName = isWindowsTarget ? 'luixiang-mcp.exe' : 'luixiang-mcp';
  const outputDir = targetTriple
    ? path.join(targetBaseDir, targetTriple, profileDir)
    : path.join(targetBaseDir, profileDir);

  return {
    command,
    release,
    targetTriple,
    cargoArgs,
    expectedBinaryPath: path.join(outputDir, binFileName),
  };
}

export function verifyMcpBinaryExists(expectedBinaryPath, existsFn = fs.existsSync) {
  if (!existsFn(expectedBinaryPath)) {
    throw new Error(
      `Expected MCP helper binary was not found before Tauri packaging: ${expectedBinaryPath}`
    );
  }
}

export function buildTauriInvocation(
  args,
  { rootDir = repoRoot, execPath = process.execPath } = {}
) {
  const tauriEntrypoint = path.join(rootDir, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
  return {
    command: execPath,
    args: [tauriEntrypoint, ...args],
    options: {
      cwd: path.join(rootDir, 'rust-windows'),
      stdio: 'inherit',
      shell: false,
    },
    entrypoint: tauriEntrypoint,
  };
}

export function main(args = process.argv.slice(2)) {
  const mcpPlan = resolveMcpBuildPlan(args);
  if (mcpPlan) {
    const mcpBuild = spawnSync('cargo', mcpPlan.cargoArgs, {
      cwd: rustDir,
      stdio: 'inherit',
      shell: false,
    });
    if (mcpBuild.error) {
      throw mcpBuild.error;
    }
    const mcpExitCode = resolveExitCode(mcpBuild);
    if (mcpExitCode !== 0) {
      process.exit(mcpExitCode);
    }
    verifyMcpBinaryExists(mcpPlan.expectedBinaryPath);
  }

  const invocation = buildTauriInvocation(args);
  if (!fs.existsSync(invocation.entrypoint)) {
    throw new Error(`Local Tauri CLI entrypoint not found at: ${invocation.entrypoint}`);
  }

  const result = spawnSync(invocation.command, invocation.args, invocation.options);
  if (result.error) {
    throw result.error;
  }
  process.exit(resolveExitCode(result));
}

const isEntrypoint =
  process.argv[1] && path.resolve(process.argv[1]) === path.resolve(__filename);
if (isEntrypoint) {
  main();
}
