import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');
const rustDir = path.join(repoRoot, 'rust-windows');

function resolveCargoOutputDir(args) {
  const isDebug = args.includes('--debug');
  const profileDir = isDebug ? 'debug' : 'release';

  let targetTriple = null;
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === '--target' && args[i + 1]) {
      targetTriple = args[i + 1];
      break;
    }
    if (args[i].startsWith('--target=')) {
      targetTriple = args[i].slice('--target='.length);
      break;
    }
  }

  return targetTriple
    ? path.join(rustDir, 'target', targetTriple, profileDir)
    : path.join(rustDir, 'target', profileDir);
}

function buildMcpHelper(args) {
  const isBuild = args[0] === 'build';
  const isDebug = args.includes('--debug');
  const cargoArgs = ['build'];
  if (isBuild && !isDebug) {
    cargoArgs.push('--release');
  }
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === '--target' && args[i + 1]) {
      cargoArgs.push('--target', args[i + 1]);
      break;
    }
    if (args[i].startsWith('--target=')) {
      cargoArgs.push(args[i]);
      break;
    }
  }
  cargoArgs.push('--bin', 'luixiang-mcp');

  const mcpBuild = spawnSync('cargo', cargoArgs, {
    cwd: rustDir,
    stdio: 'inherit',
  });
  if (mcpBuild.error) {
    throw mcpBuild.error;
  }
  if (mcpBuild.status !== 0) {
    process.exit(mcpBuild.status ?? 1);
  }
}

function verifyReleaseBinaries(args) {
  const isWin = process.platform === 'win32';
  const ext = isWin ? '.exe' : '';
  const outDir = resolveCargoOutputDir(args);
  const expected = [`luixiang${ext}`, `luixiang-mcp${ext}`];
  const missing = expected.filter((name) => !fs.existsSync(path.join(outDir, name)));
  if (missing.length > 0) {
    console.error(
      `[run-tauri] Missing required build output binaries in ${outDir}: ${missing.join(', ')}`
    );
    process.exit(1);
  }
  console.log(`[run-tauri] Verified build output binaries in ${outDir}: ${expected.join(', ')}`);
}

function main() {
  const args = process.argv.slice(2);
  if (args[0] === 'dev' || args[0] === 'build') {
    buildMcpHelper(args);
  }

  const isWin = process.platform === 'win32';
  const tauriBin = path.join(
    repoRoot,
    'node_modules',
    '.bin',
    isWin ? 'tauri.cmd' : 'tauri'
  );

  if (!fs.existsSync(tauriBin)) {
    throw new Error(`Local Tauri CLI binary not found at: ${tauriBin}`);
  }

  const result = isWin
    ? spawnSync(process.env.ComSpec || 'cmd.exe', ['/d', '/s', '/c', tauriBin, ...args], {
        cwd: rustDir,
        stdio: 'inherit',
      })
    : spawnSync(tauriBin, args, {
        cwd: rustDir,
        stdio: 'inherit',
      });

  if (result.error) {
    throw result.error;
  }
  const status = result.status ?? 0;
  if (status === 0 && args[0] === 'build') {
    verifyReleaseBinaries(args);
  }
  process.exit(status);
}

main();
