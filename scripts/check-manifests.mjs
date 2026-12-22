#!/usr/bin/env node
/**
 * Verifies cross-manifest version parity, WiX packaging guardrails, and
 * ensures docs/PACKAGING_AND_RELEASE.md contains no stale hardcoded test counts.
 *
 * Usage:
 *   node scripts/check-manifests.mjs
 *   node scripts/check-manifests.mjs --tag v0.1.0
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');

function readText(relPath) {
  const fullPath = path.join(repoRoot, relPath);
  if (!fs.existsSync(fullPath)) {
    throw new Error(`Required file not found: ${relPath}`);
  }
  return fs.readFileSync(fullPath, 'utf8');
}

function parseTagArg(argv) {
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--tag' && argv[i + 1]) {
      return argv[i + 1].trim();
    }
    if (arg.startsWith('--tag=')) {
      return arg.slice('--tag='.length).trim();
    }
  }
  if (process.env.RELEASE_TAG?.trim()) {
    return process.env.RELEASE_TAG.trim();
  }
  return null;
}

function extractCargoPackageVersion(tomlText) {
  const pkgMatch = tomlText.match(/\[package\]([\s\S]*?)(?:\n\[[^\]]+\]|$)/);
  if (!pkgMatch) return null;
  const verMatch = pkgMatch[1].match(/^\s*version\s*=\s*"([^"]+)"/m);
  return verMatch ? verMatch[1].trim() : null;
}

function extractGradleVersionName(gradleText) {
  const match = gradleText.match(/^\s*versionName\s*=\s*"([^"]+)"/m);
  return match ? match[1].trim() : null;
}

function main() {
  const errors = [];
  const tagArg = parseTagArg(process.argv.slice(2));

  // 1. Read versions from all 4 manifests
  const pkgJson = JSON.parse(readText('package.json'));
  const tauriConf = JSON.parse(readText('rust-windows/tauri.conf.json'));
  const cargoToml = readText('rust-windows/Cargo.toml');
  const gradleKts = readText('app-android/app/build.gradle.kts');

  const manifests = [
    { file: 'package.json', field: 'version', value: pkgJson.version ?? null },
    {
      file: 'rust-windows/Cargo.toml',
      field: '[package].version',
      value: extractCargoPackageVersion(cargoToml),
    },
    {
      file: 'rust-windows/tauri.conf.json',
      field: 'version',
      value: tauriConf.version ?? null,
    },
    {
      file: 'app-android/app/build.gradle.kts',
      field: 'versionName',
      value: extractGradleVersionName(gradleKts),
    },
  ];

  const semverPattern = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/;
  for (const m of manifests) {
    if (!m.value) {
      errors.push(`${m.file}: missing ${m.field}`);
    } else if (!semverPattern.test(m.value)) {
      errors.push(`${m.file}: ${m.field}="${m.value}" is not valid semver (expected X.Y.Z)`);
    }
  }

  const distinctVersions = [...new Set(manifests.map((m) => m.value).filter(Boolean))];
  if (distinctVersions.length > 1) {
    const summary = manifests.map((m) => `${m.file} (${m.field}=${m.value ?? 'MISSING'})`).join(', ');
    errors.push(`Cross-manifest version mismatch detected: ${summary}`);
  }

  // Optional release tag check (e.g. --tag v0.1.0)
  if (tagArg) {
    const normalizedTag = tagArg.startsWith('v') ? tagArg.slice(1) : tagArg;
    if (!semverPattern.test(normalizedTag)) {
      errors.push(`Release tag "${tagArg}" is not valid semver (expected vX.Y.Z)`);
    } else if (distinctVersions.length === 1 && distinctVersions[0] !== normalizedTag) {
      errors.push(
        `Release tag "${tagArg}" (${normalizedTag}) does not match manifest version "${distinctVersions[0]}"`
      );
    }
  }

  // 2. Guardrail: never declare luixiang-mcp in bundle.externalBin (triggers WiX LGHT0204)
  const externalBin = tauriConf?.bundle?.externalBin;
  if (Array.isArray(externalBin)) {
    const badEntries = externalBin.filter((entry) =>
      String(entry).toLowerCase().includes('luixiang-mcp')
    );
    if (badEntries.length > 0) {
      errors.push(
        `rust-windows/tauri.conf.json: bundle.externalBin must not include luixiang-mcp (triggers WiX LGHT0204): ${badEntries.join(', ')}`
      );
    }
  }

  // 3. Verify docs/PACKAGING_AND_RELEASE.md has no stale hardcoded test counts
  const packagingDocPath = 'docs/PACKAGING_AND_RELEASE.md';
  const packagingDoc = readText(packagingDocPath);
  const staleCountPatterns = [
    {
      label: 'hardcoded pass fraction (N/N)',
      regex: /\(\s*\d+\s*\/\s*\d+\s*\)/g,
    },
    {
      label: 'hardcoded declared Rust test count',
      regex: /\b\d+\s+declarados\b/gi,
    },
    {
      label: 'hardcoded Rust lib + bin test breakdown',
      regex: /\b\d+\s+lib\s*\+\s*\d+/gi,
    },
    {
      label: 'hardcoded TS/Rust/Android test count',
      regex: /\b\d+\s+(?:TS|TypeScript|Rust|Android)\s+tests?\b/gi,
    },
  ];

  const docLines = packagingDoc.split(/\r?\n/);
  docLines.forEach((line, idx) => {
    for (const { label, regex } of staleCountPatterns) {
      regex.lastIndex = 0;
      const match = regex.exec(line);
      if (match) {
        errors.push(
          `${packagingDocPath}:${idx + 1}: contains stale ${label} ("${match[0]}") — reference CI jobs instead`
        );
      }
    }
  });

  if (errors.length > 0) {
    console.error('[check-manifests] FAILED:');
    for (const err of errors) {
      console.error(`  - ${err}`);
    }
    process.exit(1);
  }

  const version = distinctVersions[0];
  console.log(
    `[check-manifests] OK: all 4 manifests aligned at v${version}${
      tagArg ? ` (matches tag ${tagArg})` : ''
    }, WiX externalBin guardrail clean, docs/PACKAGING_AND_RELEASE.md has no stale test counts.`
  );
}

main();
