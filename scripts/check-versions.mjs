import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');

function readText(relPath) {
  return fs.readFileSync(path.join(repoRoot, relPath), 'utf8');
}

function readPackageJsonVersion() {
  const pkg = JSON.parse(readText('package.json'));
  if (typeof pkg.version !== 'string' || !pkg.version.trim()) {
    throw new Error('Could not read version from package.json');
  }
  return pkg.version.trim();
}

function readCargoTomlVersion() {
  const content = readText('rust-windows/Cargo.toml');
  const packageSectionMatch = content.match(/\[package\]([\s\S]*?)(?:\n\[|$)/);
  if (!packageSectionMatch) {
    throw new Error('Could not find [package] section in rust-windows/Cargo.toml');
  }
  const versionMatch = packageSectionMatch[1].match(/^\s*version\s*=\s*"([^"]+)"/m);
  if (!versionMatch?.[1]) {
    throw new Error('Could not read [package].version from rust-windows/Cargo.toml');
  }
  return versionMatch[1].trim();
}

function readTauriConfVersion() {
  const conf = JSON.parse(readText('rust-windows/tauri.conf.json'));
  if (typeof conf.version !== 'string' || !conf.version.trim()) {
    throw new Error('Could not read version from rust-windows/tauri.conf.json');
  }
  return conf.version.trim();
}

function readAndroidVersionName() {
  const content = readText('app-android/app/build.gradle.kts');
  const match = content.match(/^\s*versionName\s*=\s*"([^"]+)"/m);
  if (!match?.[1]) {
    throw new Error('Could not read versionName from app-android/app/build.gradle.kts');
  }
  return match[1].trim();
}

function main() {
  const entries = [
    { file: 'package.json', version: readPackageJsonVersion() },
    { file: 'rust-windows/Cargo.toml', version: readCargoTomlVersion() },
    { file: 'rust-windows/tauri.conf.json', version: readTauriConfVersion() },
    { file: 'app-android/app/build.gradle.kts', version: readAndroidVersionName() },
  ];

  const expected = entries[0].version;
  const mismatches = entries.filter((entry) => entry.version !== expected);

  if (mismatches.length > 0) {
    console.error('Version mismatch detected across release manifests:');
    for (const entry of entries) {
      const marker = entry.version === expected ? 'OK' : 'MISMATCH';
      console.error(`  [${marker}] ${entry.file}: ${entry.version}`);
    }
    process.exit(1);
  }

  console.log(`All release manifests are aligned at version ${expected}:`);
  for (const entry of entries) {
    console.log(`  [OK] ${entry.file}: ${entry.version}`);
  }
}

main();
