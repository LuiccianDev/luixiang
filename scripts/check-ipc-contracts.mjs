#!/usr/bin/env node
/**
 * Verifies Tauri IPC contract parity across:
 *   - Rust #[tauri::command] handlers & generate_handler![] registration
 *   - TypeScript invokeNative() calls in src/engine/nativeIpc.ts
 *   - Rust emitted events (.emit / emit_json / .emit_to) vs TS listenNativeEvent()
 *   - Documented commands and push events in docs/IPC_CONTRACTS.md
 *
 * Pre-existing known event drift is tracked in explicit baseline allowlists;
 * any NEW mismatch fails immediately. Pass --strict to disable allowlists.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');
const strictMode = process.argv.includes('--strict');

// Pre-existing Rust-emitted events not yet consumed by a React listener (tracked for remediation).
const BASELINE_UNCONSUMED_RUST_EVENTS = new Set([
  'bridge:audio_output_selected',
  'bridge:macro_action',
  'bridge:obs_toggled',
  'bridge:power_profile_set',
  'bridge:rule_toggled',
  'mcp:ring_preset_triggered',
]);

// Pre-existing TS listeners whose Rust emitter was removed/refactored (tracked for remediation).
const BASELINE_ORPHANED_TS_EVENTS = new Set([
  'notch:open_settings',
]);

// Pre-existing Rust-emitted events not yet documented in docs/IPC_CONTRACTS.md (tracked for remediation).
const BASELINE_UNDOCUMENTED_RUST_EVENTS = new Set([
  'audio:updated',
  'bridge:audio_output_selected',
  'bridge:macro_action',
  'bridge:notch_control',
  'bridge:note_deleted',
  'bridge:note_upsert',
  'bridge:obs_toggled',
  'bridge:pomodoro_control',
  'bridge:power_profile_set',
  'bridge:rule_toggled',
  'bridge:stay_awake_set',
  'brightness:updated',
  'clipboard:entry_added',
  'mcp:items_deleted',
  'mcp:notch_notify',
  'mcp:notch_status_banner',
  'mcp:plugin_toggled',
  'mcp:ring_preset_triggered',
  'mcp:settings_patched',
  'mcp:shelf_updated',
  'mcp:todo_created',
  'mcp:water_logged',
  'media:updated',
  'notch:monitor_changed',
  'notch:native_cursor',
  'notch:native_hover',
  'notch:settings_window_closed',
  'notch:settings_window_opened',
  'settings:focus_tab',
  'settings:visibility',
]);

function walkFiles(relDir, predicate) {
  const results = [];
  const startDir = path.join(repoRoot, relDir);
  if (!fs.existsSync(startDir)) return results;

  function visit(dir) {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        visit(full);
      } else {
        const rel = path.relative(repoRoot, full).replace(/\\/g, '/');
        if (predicate(rel)) results.push(rel);
      }
    }
  }
  visit(startDir);
  return results.sort();
}

function lineNumberAt(text, index) {
  let line = 1;
  for (let i = 0; i < index && i < text.length; i += 1) {
    if (text.charCodeAt(i) === 10) line += 1;
  }
  return line;
}

function stripRustTestModules(source) {
  const cfgTestIdx = source.search(/#\[cfg\(test\)\]/);
  return cfgTestIdx === -1 ? source : source.slice(0, cfgTestIdx);
}

function readRel(relPath) {
  return fs.readFileSync(path.join(repoRoot, relPath), 'utf8');
}

function main() {
  const errors = [];
  const warnings = [];

  // --- 1. Extract Rust #[tauri::command] handlers ---
  const rustFiles = walkFiles('rust-windows/src', (rel) => rel.endsWith('.rs'));
  const rustCommands = new Map(); // name -> { file, line }

  for (const file of rustFiles) {
    if (file.endsWith('/tests.rs') || file.endsWith('_test.rs')) continue;
    const raw = stripRustTestModules(readRel(file));
    const cmdRe = /#\[tauri::command\][\s\S]*?pub\s+(?:async\s+)?fn\s+([a-z0-9_]+)\s*\(/g;
    for (const match of raw.matchAll(cmdRe)) {
      const name = match[1];
      rustCommands.set(name, { file, line: lineNumberAt(raw, match.index ?? 0) });
    }
  }

  // --- 2. Extract registered commands in rust-windows/src/main.rs ---
  const mainRsPath = 'rust-windows/src/main.rs';
  const mainRs = readRel(mainRsPath);
  const genHandlerMatch = mainRs.match(/tauri::generate_handler!\[([\s\S]*?)\]/);
  const registeredCommands = new Map();
  if (!genHandlerMatch) {
    errors.push(`${mainRsPath}: could not locate tauri::generate_handler![...]`);
  } else {
    const baseOffset = genHandlerMatch.index ?? 0;
    for (const match of genHandlerMatch[1].matchAll(/(?:[a-z0-9_]+::)*([a-z0-9_]+)\s*,/g)) {
      const name = match[1];
      registeredCommands.set(name, {
        file: mainRsPath,
        line: lineNumberAt(mainRs, baseOffset + (match.index ?? 0)),
      });
    }
  }

  // --- 3. Extract TypeScript invokeNative() calls in src/engine/nativeIpc.ts ---
  const nativeIpcPath = 'src/engine/nativeIpc.ts';
  const nativeIpcText = readRel(nativeIpcPath);
  const tsCommands = new Map();
  const invokeRe = /invokeNative(?:<[\s\S]*?>)?\(\s*['"]([a-z0-9_]+)['"]/g;
  for (const match of nativeIpcText.matchAll(invokeRe)) {
    const name = match[1];
    if (!tsCommands.has(name)) {
      tsCommands.set(name, {
        file: nativeIpcPath,
        line: lineNumberAt(nativeIpcText, match.index ?? 0),
      });
    }
  }

  // --- 4. Extract documented commands & events in docs/IPC_CONTRACTS.md ---
  const ipcDocPath = 'docs/IPC_CONTRACTS.md';
  const ipcDocText = readRel(ipcDocPath);
  const docCommands = new Set();
  const docCommandPrefixes = [];
  const docEvents = new Set();

  for (const match of ipcDocText.matchAll(/`([a-z0-9_:*]+)`/g)) {
    const token = match[1];
    if (token.includes(':')) {
      docEvents.add(token);
    } else if (token.endsWith('*') && token.includes('_')) {
      docCommandPrefixes.push(token.slice(0, -1));
    } else if (token.includes('_')) {
      docCommands.add(token);
    }
  }

  const isCommandDocumented = (cmd) =>
    docCommands.has(cmd) || docCommandPrefixes.some((prefix) => cmd.startsWith(prefix));

  // --- Command parity assertions (strict, zero allowlist) ---
  for (const [cmd, loc] of rustCommands) {
    if (!registeredCommands.has(cmd)) {
      errors.push(`${loc.file}:${loc.line}: Rust #[tauri::command] "${cmd}" is not registered in ${mainRsPath} generate_handler![]`);
    }
    if (!tsCommands.has(cmd)) {
      errors.push(`${loc.file}:${loc.line}: Rust #[tauri::command] "${cmd}" is missing from ${nativeIpcPath}`);
    }
    if (!isCommandDocumented(cmd)) {
      errors.push(`${loc.file}:${loc.line}: Rust #[tauri::command] "${cmd}" is undocumented in ${ipcDocPath}`);
    }
  }

  for (const [cmd, loc] of registeredCommands) {
    if (!rustCommands.has(cmd)) {
      errors.push(`${loc.file}:${loc.line}: registered handler "${cmd}" has no matching #[tauri::command] definition`);
    }
  }

  for (const [cmd, loc] of tsCommands) {
    if (!rustCommands.has(cmd)) {
      errors.push(`${loc.file}:${loc.line}: TS invokeNative("${cmd}") has no matching Rust #[tauri::command]`);
    }
  }

  // --- 5. Extract Rust emitted events (.emit, emit_json, .emit_to) ---
  const rustEvents = new Map(); // event -> { file, line }
  for (const file of rustFiles) {
    if (file.endsWith('/tests.rs') || file.endsWith('_test.rs')) continue;
    const raw = stripRustTestModules(readRel(file));
    const patterns = [
      /(?:\.emit|emit_json)\(\s*"([a-z0-9_]+:[a-z0-9_]+)"/g,
      /\.emit_to\(\s*[^,]+,\s*"([a-z0-9_]+:[a-z0-9_]+)"/g,
    ];
    for (const re of patterns) {
      for (const match of raw.matchAll(re)) {
        const ev = match[1];
        if (!rustEvents.has(ev)) {
          rustEvents.set(ev, { file, line: lineNumberAt(raw, match.index ?? 0) });
        }
      }
    }
  }

  // --- 6. Extract TS listened events (src/App.tsx + all non-test src/ files) & relayed settings events ---
  const tsFiles = walkFiles(
    'src',
    (rel) => (rel.endsWith('.ts') || rel.endsWith('.tsx')) && !rel.endsWith('.test.ts')
  );
  const tsListenedEvents = new Map(); // event -> Array<{ file, line }>
  const tsRelayedEvents = new Set();

  for (const file of tsFiles) {
    const text = readRel(file);
    for (const match of text.matchAll(
      /listenNativeEvent(?:<[\s\S]*?>)?\(\s*['"]([a-z0-9_]+:[a-z0-9_]+)['"]/g
    )) {
      const ev = match[1];
      const list = tsListenedEvents.get(ev) ?? [];
      list.push({ file, line: lineNumberAt(text, match.index ?? 0) });
      tsListenedEvents.set(ev, list);
    }
    for (const match of text.matchAll(
      /nativeRelaySettingsEvent\(\s*['"](?:main|settings)['"]\s*,\s*['"]([a-z0-9_]+:[a-z0-9_]+)['"]/g
    )) {
      tsRelayedEvents.add(match[1]);
    }
  }

  // --- Event parity assertions ---
  for (const [ev, locs] of tsListenedEvents) {
    if (!rustEvents.has(ev) && !tsRelayedEvents.has(ev)) {
      if (!strictMode && BASELINE_ORPHANED_TS_EVENTS.has(ev)) {
        continue;
      }
      const first = locs[0];
      errors.push(
        `${first.file}:${first.line}: TS listenNativeEvent("${ev}") does not match any Rust-emitted or window_settings_relay event`
      );
    }
  }

  for (const [ev, loc] of rustEvents) {
    if (!tsListenedEvents.has(ev)) {
      if (!strictMode && BASELINE_UNCONSUMED_RUST_EVENTS.has(ev)) {
        continue;
      }
      errors.push(
        `${loc.file}:${loc.line}: Rust emits "${ev}" but no TS listenNativeEvent("${ev}") listener exists`
      );
    }
    if (!docEvents.has(ev)) {
      if (!strictMode && BASELINE_UNDOCUMENTED_RUST_EVENTS.has(ev)) {
        continue;
      }
      errors.push(
        `${loc.file}:${loc.line}: Rust emits "${ev}" which is undocumented in ${ipcDocPath}`
      );
    }
  }

  // Warn if allowlisted events were fixed so maintainers can shrink the baseline
  for (const ev of BASELINE_UNCONSUMED_RUST_EVENTS) {
    if (tsListenedEvents.has(ev)) {
      warnings.push(`Baseline unconsumed event "${ev}" is now consumed — remove from BASELINE_UNCONSUMED_RUST_EVENTS`);
    }
  }
  for (const ev of BASELINE_UNDOCUMENTED_RUST_EVENTS) {
    if (docEvents.has(ev)) {
      warnings.push(`Baseline undocumented event "${ev}" is now documented — remove from BASELINE_UNDOCUMENTED_RUST_EVENTS`);
    }
  }

  if (warnings.length > 0) {
    console.warn('[check-ipc-contracts] Notes:');
    for (const w of warnings) console.warn(`  - ${w}`);
  }

  if (errors.length > 0) {
    console.error('[check-ipc-contracts] FAILED:');
    for (const err of errors) {
      console.error(`  - ${err}`);
    }
    process.exit(1);
  }

  console.log(
    `[check-ipc-contracts] OK: ${rustCommands.size} Tauri commands verified 1:1 (Rust ↔ generate_handler ↔ nativeIpc.ts ↔ IPC_CONTRACTS.md); ${rustEvents.size} Rust events & ${tsListenedEvents.size} TS listeners checked${
      strictMode ? ' (strict mode)' : ''
    }.`
  );
}

main();
