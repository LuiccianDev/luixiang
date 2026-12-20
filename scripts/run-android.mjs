import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '..');
const androidDir = path.join(repoRoot, 'app-android');

function resolveAndroidSdkDir() {
  const candidates = [
    process.env.ANDROID_HOME,
    process.env.ANDROID_SDK_ROOT,
  ];
  if (process.platform === 'win32' && process.env.LOCALAPPDATA) {
    candidates.push(path.join(process.env.LOCALAPPDATA, 'Android', 'Sdk'));
  } else if (process.platform === 'darwin') {
    candidates.push(path.join(os.homedir(), 'Library', 'Android', 'sdk'));
  } else {
    candidates.push(path.join(os.homedir(), 'Android', 'Sdk'));
  }
  return candidates.find((dir) => dir && fs.existsSync(dir)) ?? null;
}

function resolveAdbBinary(sdkDir) {
  const adbName = process.platform === 'win32' ? 'adb.exe' : 'adb';
  if (sdkDir) {
    const sdkAdb = path.join(sdkDir, 'platform-tools', adbName);
    if (fs.existsSync(sdkAdb)) {
      return sdkAdb;
    }
  }
  const probe = spawnSync(adbName, ['version'], { stdio: 'ignore' });
  if (!probe.error && probe.status === 0) {
    return adbName;
  }
  return null;
}

function runAdbReverse(portArg) {
  const port = portArg && /^\d+$/.test(portArg) ? Number(portArg) : 8765;
  if (port < 1 || port > 65535) {
    console.error(`Invalid port for adb reverse: ${portArg}`);
    process.exit(1);
  }
  const sdkDir = resolveAndroidSdkDir();
  const adb = resolveAdbBinary(sdkDir);
  if (!adb) {
    console.error(
      'adb binary not found. Install Android SDK Platform-Tools or set ANDROID_HOME/PATH.'
    );
    process.exit(1);
  }
  const res = spawnSync(adb, ['reverse', `tcp:${port}`, `tcp:${port}`], {
    stdio: 'inherit',
  });
  if (res.error) {
    throw res.error;
  }
  process.exit(res.status ?? 0);
}

function runGradle(args) {
  const sdkDir = resolveAndroidSdkDir();
  const env = { ...process.env };
  if (sdkDir) {
    if (!env.ANDROID_HOME) env.ANDROID_HOME = sdkDir;
    if (!env.ANDROID_SDK_ROOT) env.ANDROID_SDK_ROOT = sdkDir;
  } else if (!fs.existsSync(path.join(androidDir, 'local.properties'))) {
    console.warn(
      'Warning: ANDROID_HOME is not set and default Android SDK directory was not found.'
    );
  }

  const isWin = process.platform === 'win32';
  const gradlew = path.join(androidDir, isWin ? 'gradlew.bat' : 'gradlew');
  if (!fs.existsSync(gradlew)) {
    throw new Error(`Gradle wrapper not found at: ${gradlew}`);
  }

  if (args.includes(':app:assembleDebug')) {
    const debugKeystore = path.join(androidDir, 'debug.keystore');
    if (!fs.existsSync(debugKeystore)) {
      console.warn(
        'Note: app-android/debug.keystore is missing. Create a local debug keystore or run from Android Studio if signing fails.'
      );
    }
  }

  const result = isWin
    ? spawnSync(process.env.ComSpec || 'cmd.exe', ['/d', '/s', '/c', gradlew, ...args], {
        cwd: androidDir,
        env,
        stdio: 'inherit',
      })
    : spawnSync('sh', [gradlew, ...args], {
        cwd: androidDir,
        env,
        stdio: 'inherit',
      });

  if (result.error) {
    throw result.error;
  }
  process.exit(result.status ?? 0);
}

function main() {
  const args = process.argv.slice(2);
  if (args.length === 0) {
    console.error(
      'Usage: node scripts/run-android.mjs <adb-reverse [port] | gradle-task ...>'
    );
    process.exit(1);
  }

  if (args[0] === 'adb-reverse') {
    runAdbReverse(args[1]);
    return;
  }

  runGradle(args);
}

main();
