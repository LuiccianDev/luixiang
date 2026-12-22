import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');

const SEMVER_RE = /^\d+\.\d+\.\d+$/;

function readUtf8(relPath) {
  return fs.readFileSync(path.join(repoRoot, relPath), 'utf8');
}

function writeUtf8(relPath, content) {
  fs.writeFileSync(path.join(repoRoot, relPath), content, 'utf8');
}

function parsePackageVersion(text) {
  const pkg = JSON.parse(text);
  return String(pkg.version || '').trim();
}

function parseCargoPackageVersion(text) {
  const pkgSection = text.match(/\[package\][\s\S]*?(?=\r?\n\[|$)/);
  if (!pkgSection) {
    throw new Error('Could not locate [package] section in rust-windows/Cargo.toml');
  }
  const match = pkgSection[0].match(/^version\s*=\s*"([^"]+)"/m);
  if (!match) {
    throw new Error('Could not locate version in [package] section of rust-windows/Cargo.toml');
  }
  return match[1].trim();
}

function parseTauriVersion(text) {
  const conf = JSON.parse(text);
  return {
    version: String(conf.version || '').trim(),
    externalBin: Array.isArray(conf.bundle?.externalBin) ? conf.bundle.externalBin : [],
  };
}

function parseAndroidVersionName(text) {
  const match = text.match(/versionName\s*=\s*"([^"]+)"/);
  if (!match) {
    throw new Error('Could not locate versionName in app-android/app/build.gradle.kts');
  }
  return match[1].trim();
}

function hasCargoBin(text, binName) {
  const binRegex = new RegExp(`\\[\\[bin\\]\\][\\s\\S]*?name\\s*=\\s*"${binName}"`, 'm');
  return binRegex.test(text);
}

function extractChangelogSection(changelogText, version) {
  const escaped = version.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const re = new RegExp(`^## \\[${escaped}\\][^\\n]*\\r?\\n([\\s\\S]*?)(?=^## \\[|(?![\\s\\S]))`, 'm');
  const match = changelogText.match(re);
  return match ? match[1].trim() : null;
}

function verify({ expectTag } = {}) {
  const errors = [];

  const pkgText = readUtf8('package.json');
  const cargoText = readUtf8('rust-windows/Cargo.toml');
  const tauriText = readUtf8('rust-windows/tauri.conf.json');
  const gradleText = readUtf8('app-android/app/build.gradle.kts');
  const changelogText = readUtf8('CHANGELOG.md');

  const pkgVer = parsePackageVersion(pkgText);
  const cargoVer = parseCargoPackageVersion(cargoText);
  const tauriParsed = parseTauriVersion(tauriText);
  const tauriVer = tauriParsed.version;
  const androidVer = parseAndroidVersionName(gradleText);

  const manifests = [
    ['package.json', pkgVer],
    ['rust-windows/Cargo.toml', cargoVer],
    ['rust-windows/tauri.conf.json', tauriVer],
    ['app-android/app/build.gradle.kts', androidVer],
  ];

  for (const [file, ver] of manifests) {
    if (!SEMVER_RE.test(ver)) {
      errors.push(`${file}: invalid SemVer version "${ver}" (expected X.Y.Z)`);
    }
  }

  const uniqueVersions = new Set(manifests.map(([, v]) => v));
  if (uniqueVersions.size !== 1) {
    const details = manifests.map(([f, v]) => `${f}=${v}`).join(', ');
    errors.push(`Version mismatch across manifests: ${details}`);
  }

  const duplicateExternalBin = tauriParsed.externalBin.some((entry) =>
    String(entry).includes('luixiang-mcp')
  );
  if (duplicateExternalBin) {
    errors.push(
      'rust-windows/tauri.conf.json: bundle.externalBin must not include luixiang-mcp (causes WiX LGHT0204 ICE30 collision; already declared as [[bin]] in Cargo.toml)'
    );
  }

  for (const requiredBin of ['luixiang', 'luixiang-mcp']) {
    if (!hasCargoBin(cargoText, requiredBin)) {
      errors.push(`rust-windows/Cargo.toml: missing required [[bin]] entry "${requiredBin}"`);
    }
  }

  if (expectTag) {
    const normalizedTag = expectTag.trim();
    if (!normalizedTag.startsWith('v')) {
      errors.push(`Release tag must start with "v", got "${normalizedTag}"`);
    } else {
      const tagVer = normalizedTag.slice(1);
      if (!SEMVER_RE.test(tagVer)) {
        errors.push(`Release tag "${normalizedTag}" is not valid vX.Y.Z SemVer`);
      } else if (tagVer !== pkgVer) {
        errors.push(`Tag version (${tagVer}) does not match manifest version (${pkgVer})`);
      } else {
        const section = extractChangelogSection(changelogText, tagVer);
        if (!section) {
          errors.push(`CHANGELOG.md: missing or empty section "## [${tagVer}]" for release ${normalizedTag}`);
        }
      }
    }
  }

  if (errors.length > 0) {
    for (const err of errors) {
      console.error(`ERROR: ${err}`);
    }
    process.exit(1);
  }

  console.log(
    `OK: All 4 manifests aligned at v${pkgVer}; Cargo [[bin]] & WiX externalBin guardrails verified.${expectTag ? ` Tag ${expectTag} verified.` : ''}`
  );
}

function setVersion(targetVersion) {
  const ver = targetVersion.trim().replace(/^v/, '');
  if (!SEMVER_RE.test(ver)) {
    console.error(`ERROR: Invalid semantic version "${targetVersion}". Expected X.Y.Z.`);
    process.exit(1);
  }

  const pkgText = readUtf8('package.json');
  const currentVer = parsePackageVersion(pkgText);
  const pkgUpdated = pkgText.replace(
    /("version"\s*:\s*")([^"]+)(")/,
    `$1${ver}$3`
  );
  writeUtf8('package.json', pkgUpdated);

  const cargoText = readUtf8('rust-windows/Cargo.toml');
  const cargoUpdated = cargoText.replace(
    /(\[package\][\s\S]*?\nversion\s*=\s*")([^"]+)(")/,
    `$1${ver}$3`
  );
  writeUtf8('rust-windows/Cargo.toml', cargoUpdated);

  const tauriText = readUtf8('rust-windows/tauri.conf.json');
  const tauriUpdated = tauriText.replace(
    /("version"\s*:\s*")([^"]+)(")/,
    `$1${ver}$3`
  );
  writeUtf8('rust-windows/tauri.conf.json', tauriUpdated);

  let gradleText = readUtf8('app-android/app/build.gradle.kts');
  if (ver !== currentVer) {
    const codeMatch = gradleText.match(/versionCode\s*=\s*(\d+)/);
    if (codeMatch) {
      const nextCode = Number(codeMatch[1]) + 1;
      gradleText = gradleText.replace(/versionCode\s*=\s*\d+/, `versionCode = ${nextCode}`);
    }
  }
  gradleText = gradleText.replace(/versionName\s*=\s*"[^"]+"/, `versionName = "${ver}"`);
  writeUtf8('app-android/app/build.gradle.kts', gradleText);

  const changelogText = readUtf8('CHANGELOG.md');
  if (!extractChangelogSection(changelogText, ver)) {
    const today = new Date().toISOString().slice(0, 10);
    const unreleasedRe = /^## \[Unreleased\]\r?\n([\s\S]*?)(?=\r?\n---|\r?\n## \[|$)/m;
    const match = changelogText.match(unreleasedRe);
    if (match) {
      const body = match[1].trim() || '### Changed\n\n- Release preparation.';
      const replacement = `## [Unreleased]\n\n---\n\n## [${ver}] - ${today}\n\n${body}`;
      writeUtf8('CHANGELOG.md', changelogText.replace(unreleasedRe, replacement));
    }
  }

  console.log(`Updated manifests and CHANGELOG.md to v${ver}.`);
}

function extractNotes(tagOrVersion, outputPath) {
  const ver = tagOrVersion.trim().replace(/^v/, '');
  const changelogText = readUtf8('CHANGELOG.md');
  const section = extractChangelogSection(changelogText, ver);
  const notes = section
    ? `${section}\n`
    : `Release v${ver}.\n`;

  if (outputPath) {
    fs.writeFileSync(path.resolve(outputPath), notes, 'utf8');
    console.log(`Wrote release notes for v${ver} to ${outputPath}.`);
  } else {
    process.stdout.write(notes);
  }
}

function main() {
  const args = process.argv.slice(2);
  if (args.length === 0 || args.includes('--help') || args.includes('-h')) {
    console.log(
      'Usage:\n' +
      '  node scripts/release.mjs --check [--expect-tag vX.Y.Z]\n' +
      '  node scripts/release.mjs --set-version X.Y.Z\n' +
      '  node scripts/release.mjs --extract-notes vX.Y.Z [--output file.md]'
    );
    process.exit(0);
  }

  if (args.includes('--check')) {
    const tagIdx = args.indexOf('--expect-tag');
    const expectTag = tagIdx !== -1 ? args[tagIdx + 1] : undefined;
    verify({ expectTag });
    return;
  }

  const setIdx = args.indexOf('--set-version');
  if (setIdx !== -1) {
    const target = args[setIdx + 1];
    if (!target) {
      console.error('ERROR: --set-version requires a version argument');
      process.exit(1);
    }
    setVersion(target);
    return;
  }

  const notesIdx = args.indexOf('--extract-notes');
  if (notesIdx !== -1) {
    const target = args[notesIdx + 1];
    if (!target) {
      console.error('ERROR: --extract-notes requires a tag or version argument');
      process.exit(1);
    }
    const outIdx = args.indexOf('--output');
    const output = outIdx !== -1 ? args[outIdx + 1] : undefined;
    extractNotes(target, output);
    return;
  }

  console.error(`ERROR: Unknown arguments: ${args.join(' ')}`);
  process.exit(1);
}

main();
