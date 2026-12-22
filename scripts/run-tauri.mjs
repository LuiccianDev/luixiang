import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { resolveExitCode } from './process-exit.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');
const rustDir = path.join(repoRoot, 'rust-windows');

function main() {
  const args = process.argv.slice(2);
  if (args[0] === 'dev') {
    const mcpBuild = spawnSync('cargo', ['build', '--bin', 'luixiang-mcp'], {
      cwd: rustDir,
      stdio: 'inherit',
    });
    if (mcpBuild.error) {
      throw mcpBuild.error;
    }
    const mcpExitCode = resolveExitCode(mcpBuild);
    if (mcpExitCode !== 0) {
      process.exit(mcpExitCode);
    }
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
  process.exit(resolveExitCode(result));
}

main();
