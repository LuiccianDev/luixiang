#!/usr/bin/env node
/**
 * Verifies DeskDeck Bridge v1.2 cross-stack contract parity across:
 *   - rust-windows/src/android_bridge.rs & rust-windows/src/bridge_server/
 *   - src/engine/connections.ts
 *   - app-android/ (BridgeCommandPayloads.kt, BridgeMessageParser.kt,
 *     QrPairingParser.kt, HostTelemetryRepository.kt, HostMonitorService.kt,
 *     BluetoothRfcommConnector.kt)
 *
 * Pre-existing known optional telemetry differences are tracked in an explicit
 * baseline allowlist; any NEW mismatch fails immediately. Pass --strict to
 * disable allowlists.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');
const strictMode = process.argv.includes('--strict');

// Rust inbound aliases kept for backward compatibility (v1.1/v1.2).
const KNOWN_RUST_INBOUND_ALIASES = new Set(['brightness']);

// Envelope / bridge metadata keys emitted alongside telemetry in collect_system_snapshot_json.
const RUST_TELEMETRY_ENVELOPE_KEYS = new Set([
  'ok',
  'type',
  'timestampMs',
  'activeClients',
  'stayAwake',
  'devPorts',
  'media',
  'ramPercent',
  'brightnessPercent',
  'powerProfile',
]);

// Core telemetry fields required on BOTH Rust and Android.
const REQUIRED_SHARED_TELEMETRY_KEYS = ['cpuPercent', 'ramUsedGb', 'ramTotalGb'];

// Pre-existing optional Android telemetry fields not yet populated by Rust (tracked for remediation).
const BASELINE_ANDROID_OPTIONAL_TELEMETRY_KEYS = new Set([
  'battery',
  'batteryCharging',
  'batteryPercent',
  'cpu',
  'cpuModel',
  'cpuTempC',
  'disks',
  'gpu',
  'gpuModel',
  'gpuPercent',
  'gpuPowerW',
  'gpuTempC',
  'netDownKbps',
  'netUpKbps',
  'packetLoss',
  'packetLossPercent',
  'pingMs',
  'processes',
  'uptime',
  'vramTotalGb',
  'vramUsedGb',
]);

// Required QR keys that MUST be emitted by TS and validated by Android.
const REQUIRED_QR_KEYS = ['v', 'sessionId', 'host', 'port', 'certSha256', 'expiresInSec'];

// Forbidden plaintext secret keys in QR payloads (zero-secrets invariant).
const FORBIDDEN_QR_SECRET_KEYS = new Set(['token', 'authToken', 'bearerToken']);

function readRel(relPath) {
  const full = path.join(repoRoot, relPath);
  if (!fs.existsSync(full)) {
    throw new Error(`Required file not found: ${relPath}`);
  }
  return fs.readFileSync(full, 'utf8');
}

function stripRustTestModules(source) {
  const cfgTestIdx = source.search(/#\[cfg\(test\)\]/);
  return cfgTestIdx === -1 ? source : source.slice(0, cfgTestIdx);
}

function stripRustLineComments(source) {
  return source.replace(/\/\/[^\n]*/g, '');
}

function pascalToSnake(name) {
  return name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').toLowerCase();
}

function walkRustBridgeFiles() {
  const dir = path.join(repoRoot, 'rust-windows/src/bridge_server');
  return fs
    .readdirSync(dir)
    .filter((f) => f.endsWith('.rs') && f !== 'tests.rs')
    .map((f) => `rust-windows/src/bridge_server/${f}`)
    .sort();
}

function main() {
  const errors = [];

  const androidBridgeRsPath = 'rust-windows/src/android_bridge.rs';
  const btRfcommRsPath = 'rust-windows/src/bridge_server/bt_rfcomm.rs';
  const httpRoutesRsPath = 'rust-windows/src/bridge_server/http_routes.rs';
  const commandBusRsPath = 'rust-windows/src/command_bus.rs';
  const connectionsTsPath = 'src/engine/connections.ts';

  const androidPayloadsKtPath =
    'app-android/app/src/main/java/com/luixiang/deskdeck/data/bridge/BridgeCommandPayloads.kt';
  const androidParserKtPath =
    'app-android/app/src/main/java/com/luixiang/deskdeck/data/bridge/BridgeMessageParser.kt';
  const androidQrKtPath =
    'app-android/app/src/main/java/com/luixiang/deskdeck/data/bridge/QrPairingParser.kt';
  const androidTelemetryKtPath =
    'app-android/app/src/main/java/com/luixiang/deskdeck/data/telemetry/HostTelemetryRepository.kt';
  const androidMonitorKtPath =
    'app-android/app/src/main/java/com/luixiang/deskdeck/service/HostMonitorService.kt';
  const androidBtKtPath =
    'app-android/app/src/main/java/com/luixiang/deskdeck/data/bridge/BluetoothRfcommConnector.kt';

  const androidBridgeRs = stripRustTestModules(readRel(androidBridgeRsPath));
  const btRfcommRs = stripRustTestModules(readRel(btRfcommRsPath));
  const httpRoutesRs = stripRustTestModules(readRel(httpRoutesRsPath));
  const commandBusRs = stripRustTestModules(readRel(commandBusRsPath));
  const connectionsTs = readRel(connectionsTsPath);

  const androidPayloadsKt = readRel(androidPayloadsKtPath);
  const androidParserKt = readRel(androidParserKtPath);
  const androidQrKt = readRel(androidQrKtPath);
  const androidTelemetryKt = readRel(androidTelemetryKtPath);
  const androidMonitorKt = readRel(androidMonitorKtPath);
  const androidBtKt = readRel(androidBtKtPath);

  // =========================================================================
  // 1. Bridge v1.2 Inbound Message Types (Android -> Rust)
  // =========================================================================
  const enumMatch = androidBridgeRs.match(/pub enum BridgeInboundMessage\s*\{([\s\S]*?)\n\}/);
  const rustInboundTypes = new Set();
  if (!enumMatch) {
    errors.push(`${androidBridgeRsPath}: could not parse BridgeInboundMessage enum`);
  } else {
    for (const m of enumMatch[1].matchAll(/^\s{4}([A-Z][A-Za-z0-9]+)\s*\{/gm)) {
      rustInboundTypes.add(pascalToSnake(m[1]));
    }
  }
  // RFCOMM control frames handled in bt_rfcomm.rs
  if (btRfcommRs.includes('Some("auth")')) rustInboundTypes.add('auth');
  if (btRfcommRs.includes('Some("ping")')) rustInboundTypes.add('ping');

  const androidOutgoingTypes = new Set();
  for (const m of androidPayloadsKt.matchAll(/baseCommand\(\s*"([a-z0-9_]+)"\s*\)/g)) {
    androidOutgoingTypes.add(m[1]);
  }
  for (const src of [androidPayloadsKt, androidMonitorKt, androidBtKt]) {
    for (const m of src.matchAll(/\.put\(\s*"type"\s*,\s*"([a-z0-9_]+)"\s*\)/g)) {
      androidOutgoingTypes.add(m[1]);
    }
  }
  if (androidBtKt.includes('{"type":"ping"}')) {
    androidOutgoingTypes.add('ping');
  }

  for (const type of androidOutgoingTypes) {
    if (!rustInboundTypes.has(type)) {
      errors.push(
        `Bridge inbound mismatch: Android sends type="${type}" (${androidPayloadsKtPath} / ${androidBtKtPath}), but Rust ${androidBridgeRsPath} does not handle it`
      );
    }
  }
  for (const type of rustInboundTypes) {
    if (!androidOutgoingTypes.has(type) && !KNOWN_RUST_INBOUND_ALIASES.has(type)) {
      errors.push(
        `Bridge inbound mismatch: Rust accepts type="${type}" (${androidBridgeRsPath}), but Android never sends it`
      );
    }
  }

  // =========================================================================
  // 2. Bridge v1.2 Outbound Message Types (Rust -> Android)
  // =========================================================================
  const rustOutboundTypes = new Set();
  const rustOutboundSources = [
    ...walkRustBridgeFiles().map((p) => ({
      path: p,
      text: stripRustLineComments(stripRustTestModules(readRel(p))),
    })),
    { path: androidBridgeRsPath, text: stripRustLineComments(androidBridgeRs) },
    { path: commandBusRsPath, text: stripRustLineComments(commandBusRs) },
  ];
  for (const { text } of rustOutboundSources) {
    for (const m of text.matchAll(/"type"\s*:\s*"([a-z0-9_]+)"/g)) {
      rustOutboundTypes.add(m[1]);
    }
    for (const m of text.matchAll(/msg_type:\s*"([a-z0-9_]+)"\.to_string\(\)/g)) {
      rustOutboundTypes.add(m[1]);
    }
  }

  // Parse left-hand sides of `when (root.optString("type"))` in BridgeMessageParser.kt
  const androidIncomingTypes = new Set();
  const whenMatch = androidParserKt.match(/when\s*\(root\.optString\("type"\)\)\s*\{([\s\S]*?)\n\s*\}/);
  if (!whenMatch) {
    errors.push(`${androidParserKtPath}: could not parse when (root.optString("type")) block`);
  } else {
    for (const line of whenMatch[1].split(/\r?\n/)) {
      const arrowIdx = line.indexOf('->');
      if (arrowIdx === -1) continue;
      const lhs = line.slice(0, arrowIdx);
      for (const m of lhs.matchAll(/"([a-zA-Z0-9_]+)"/g)) {
        androidIncomingTypes.add(m[1]);
      }
    }
  }
  // RFCOMM control replies handled in BluetoothRfcommConnector.kt
  if (androidBtKt.includes('"auth_ack"')) androidIncomingTypes.add('auth_ack');
  if (androidBtKt.includes('"pong"')) androidIncomingTypes.add('pong');

  for (const type of rustOutboundTypes) {
    if (!androidIncomingTypes.has(type)) {
      errors.push(
        `Bridge outbound mismatch: Rust emits type="${type}", but Android ${androidParserKtPath} does not handle it`
      );
    }
  }

  // =========================================================================
  // 3. QR Pairing Payload Keys (TS <-> Rust <-> Android)
  // =========================================================================
  const qrTsMatch = connectionsTs.match(
    /export function buildPairingQrPayloadJson[\s\S]*?const payload\s*=\s*\{([\s\S]*?)\};/
  );
  const qrTsKeys = new Set();
  if (!qrTsMatch) {
    errors.push(`${connectionsTsPath}: could not parse buildPairingQrPayloadJson payload object`);
  } else {
    for (const m of qrTsMatch[1].matchAll(/^\s*([a-zA-Z0-9_]+)\s*:/gm)) {
      qrTsKeys.add(m[1]);
    }
  }

  const qrKtKeys = new Set();
  for (const m of androidQrKt.matchAll(
    /root\.(?:optString|optInt|optLong|has)\(\s*"([a-zA-Z0-9_]+)"/g
  )) {
    if (!FORBIDDEN_QR_SECRET_KEYS.has(m[1])) {
      qrKtKeys.add(m[1]);
    }
  }

  // Zero-secrets check on TS QR payload & Rust QrPairingSessionDto
  for (const forbidden of FORBIDDEN_QR_SECRET_KEYS) {
    if (qrTsKeys.has(forbidden)) {
      errors.push(`${connectionsTsPath}: QR payload must never embed secret key "${forbidden}"`);
    }
  }

  const rustQrDtoMatch = androidBridgeRs.match(/pub struct QrPairingSessionDto\s*\{([\s\S]*?)\n\}/);
  if (!rustQrDtoMatch) {
    errors.push(`${androidBridgeRsPath}: could not locate QrPairingSessionDto struct`);
  } else {
    const rustQrFields = new Set(
      [...rustQrDtoMatch[1].matchAll(/pub\s+([a-z0-9_]+)\s*:/g)].map((m) => m[1])
    );
    for (const requiredField of ['session_id', 'host_hint', 'port', 'fingerprint_sha256', 'remaining_sec']) {
      if (!rustQrFields.has(requiredField)) {
        errors.push(`${androidBridgeRsPath}: QrPairingSessionDto missing required field "${requiredField}"`);
      }
    }
    for (const forbidden of ['token', 'auth_token', 'bearer_token']) {
      if (rustQrFields.has(forbidden)) {
        errors.push(`${androidBridgeRsPath}: QrPairingSessionDto must never embed secret field "${forbidden}"`);
      }
    }
  }

  for (const key of qrTsKeys) {
    if (!qrKtKeys.has(key)) {
      errors.push(
        `QR payload mismatch: ${connectionsTsPath} emits key "${key}", but ${androidQrKtPath} does not read it`
      );
    }
  }
  for (const reqKey of REQUIRED_QR_KEYS) {
    if (!qrTsKeys.has(reqKey)) {
      errors.push(`QR payload mismatch: ${connectionsTsPath} is missing required key "${reqKey}"`);
    }
    if (!qrKtKeys.has(reqKey)) {
      errors.push(`QR payload mismatch: ${androidQrKtPath} does not read required key "${reqKey}"`);
    }
  }

  // =========================================================================
  // 4. System Telemetry Fields (Rust <-> Android)
  // =========================================================================
  const snapMatch = httpRoutesRs.match(
    /fn build_system_snapshot_json[\s\S]*?\n\}/
  );
  const rustTelemetryKeys = new Set();
  if (!snapMatch) {
    errors.push(`${httpRoutesRsPath}: could not parse build_system_snapshot_json payload`);
  } else {
    for (const m of snapMatch[0].matchAll(/payload\.insert\(\s*"([a-zA-Z0-9_]+)"/g)) {
      rustTelemetryKeys.add(m[1]);
    }
  }

  const parseMetricsMatch = androidTelemetryKt.match(/fun parseMetricsObject[\s\S]*?\n    \}/);
  const androidTelemetryKeys = new Set();
  if (!parseMetricsMatch) {
    errors.push(`${androidTelemetryKtPath}: could not parse parseMetricsObject()`);
  } else {
    for (const m of parseMetricsMatch[0].matchAll(
      /data\.(?:optIntOrNull|optFloatOrNull|optStringOrNull|optJSONArray|optJSONObject|has)\(\s*"([a-zA-Z0-9_]+)"/g
    )) {
      androidTelemetryKeys.add(m[1]);
    }
  }

  for (const reqKey of REQUIRED_SHARED_TELEMETRY_KEYS) {
    if (!rustTelemetryKeys.has(reqKey)) {
      errors.push(
        `System telemetry mismatch: ${httpRoutesRsPath} missing required field "${reqKey}"`
      );
    }
    if (!androidTelemetryKeys.has(reqKey)) {
      errors.push(
        `System telemetry mismatch: ${androidTelemetryKtPath} missing required field "${reqKey}"`
      );
    }
  }

  for (const key of rustTelemetryKeys) {
    if (!androidTelemetryKeys.has(key) && !RUST_TELEMETRY_ENVELOPE_KEYS.has(key)) {
      errors.push(
        `System telemetry mismatch: Rust ${httpRoutesRsPath} emits unknown/unparsed field "${key}" not read by ${androidTelemetryKtPath}`
      );
    }
  }

  for (const key of androidTelemetryKeys) {
    if (!rustTelemetryKeys.has(key)) {
      if (!strictMode && BASELINE_ANDROID_OPTIONAL_TELEMETRY_KEYS.has(key)) {
        continue;
      }
      errors.push(
        `System telemetry mismatch: Android ${androidTelemetryKtPath} reads field "${key}" not emitted by ${httpRoutesRsPath}`
      );
    }
  }

  if (errors.length > 0) {
    console.error('[check-bridge-contracts] FAILED:');
    for (const err of errors) {
      console.error(`  - ${err}`);
    }
    process.exit(1);
  }

  console.log(
    `[check-bridge-contracts] OK: ${androidOutgoingTypes.size} inbound types, ${rustOutboundTypes.size} outbound types, ${qrTsKeys.size} QR keys, and ${rustTelemetryKeys.size} Rust / ${androidTelemetryKeys.size} Android telemetry fields verified${
      strictMode ? ' (strict mode)' : ''
    }.`
  );
}

main();
