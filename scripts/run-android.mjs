import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { resolveExitCode } from './process-exit.mjs';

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
  const probe = spawnSync(adbName, ['version'], { stdio: 'ignore', shell: false });
  if (!probe.error && probe.status === 0) {
    return adbName;
  }
  return null;
}

export function resolveJavaBinary({
  platform = process.platform,
  javaHome = process.env.JAVA_HOME,
  existsFn = fs.existsSync,
} = {}) {
  const javaName = platform === 'win32' ? 'java.exe' : 'java';
  if (javaHome) {
    const cleanedHome = javaHome.replace(/"/g, '');
    const candidate = path.join(cleanedHome, 'bin', javaName);
    if (existsFn(candidate)) {
      return candidate;
    }
  }
  return javaName;
}

export function buildGradleInvocation(
  args,
  {
    platform = process.platform,
    androidDirPath = androidDir,
    javaHome = process.env.JAVA_HOME,
    existsFn = fs.existsSync,
  } = {}
) {
  if (platform === 'win32') {
    const wrapperJar = path.join(androidDirPath, 'gradle', 'wrapper', 'gradle-wrapper.jar');
    const javaBin = resolveJavaBinary({ platform, javaHome, existsFn });
    return {
      command: javaBin,
      args: [
        '-Xmx64m',
        '-Xms64m',
        '-Dorg.gradle.appname=gradlew',
        '-classpath',
        wrapperJar,
        'org.gradle.wrapper.GradleWrapperMain',
        ...args,
      ],
      requiredPath: wrapperJar,
      options: {
        cwd: androidDirPath,
        stdio: 'inherit',
        shell: false,
      },
    };
  }

  const gradlew = path.join(androidDirPath, 'gradlew');
  return {
    command: gradlew,
    args: [...args],
    requiredPath: gradlew,
    options: {
      cwd: androidDirPath,
      stdio: 'inherit',
      shell: false,
    },
  };
}

function resolveApplicationId() {
  const gradleFile = path.join(androidDir, 'app', 'build.gradle.kts');
  if (fs.existsSync(gradleFile)) {
    const text = fs.readFileSync(gradleFile, 'utf8');
    const match = text.match(/applicationId\s*=\s*"([^"]+)"/);
    if (match?.[1]) return match[1];
  }
  return 'com.luixiang.deskdeck';
}

function ensureDebugKeystore() {
  const debugKeystore = path.join(androidDir, 'debug.keystore');
  if (fs.existsSync(debugKeystore)) return;

  const userDebugKeystore = path.join(os.homedir(), '.android', 'debug.keystore');
  if (fs.existsSync(userDebugKeystore)) {
    fs.copyFileSync(userDebugKeystore, debugKeystore);
    console.log('Copied local ~/.android/debug.keystore to app-android/debug.keystore.');
    return;
  }

  const keytoolName = process.platform === 'win32' ? 'keytool.exe' : 'keytool';
  const res = spawnSync(
    keytoolName,
    [
      '-genkeypair',
      '-keystore',
      debugKeystore,
      '-storepass',
      'android',
      '-alias',
      'androiddebugkey',
      '-keypass',
      'android',
      '-keyalg',
      'RSA',
      '-keysize',
      '2048',
      '-validity',
      '10000',
      '-dname',
      'CN=Android Debug,O=Android,C=US',
    ],
    { stdio: 'inherit', shell: false }
  );
  if (res.error) {
    console.error(
      `Error: Could not auto-generate app-android/debug.keystore with ${keytoolName}: ${res.error.message}. Ensure JDK is on PATH.`
    );
    process.exit(1);
  }
  const exitCode = resolveExitCode(res);
  if (exitCode !== 0) {
    const reason = res.signal
      ? `signal ${res.signal} (exit code ${exitCode})`
      : `exit code ${exitCode}`;
    console.error(
      `Error: Failed to auto-generate app-android/debug.keystore with ${keytoolName} (${reason}). Ensure JDK is on PATH.`
    );
    process.exit(exitCode);
  }
}

function runAdb(adbArgs, { ignoreFailure = false } = {}) {
  const sdkDir = resolveAndroidSdkDir();
  const adb = resolveAdbBinary(sdkDir);
  if (!adb) {
    console.error(
      'adb binary not found. Install Android SDK Platform-Tools or set ANDROID_HOME/PATH.'
    );
    process.exit(1);
  }
  const res = spawnSync(adb, adbArgs, { stdio: 'inherit', shell: false });
  if (res.error) {
    throw res.error;
  }
  const code = resolveExitCode(res);
  if (!ignoreFailure && code !== 0) {
    process.exit(code);
  }
  return code;
}

function runAdbReverse(portArg) {
  const port = portArg && /^\d+$/.test(portArg) ? Number(portArg) : 8765;
  if (port < 1 || port > 65535) {
    console.error(`Invalid port for adb reverse: ${portArg}`);
    process.exit(1);
  }
  const code = runAdb(['reverse', `tcp:${port}`, `tcp:${port}`]);
  process.exit(code);
}

function execGradle(args) {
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

  const invocation = buildGradleInvocation(args);
  if (!fs.existsSync(invocation.requiredPath)) {
    throw new Error(`Gradle wrapper asset not found at: ${invocation.requiredPath}`);
  }

  const needsDebugSigning = args.some(
    (a) =>
      a === ':app:assembleDebug' ||
      a === ':app:installDebug' ||
      a === ':app:assembleLocalRelease' ||
      a === ':app:installLocalRelease'
  );
  if (needsDebugSigning) {
    ensureDebugKeystore();
  }

  const result = spawnSync(invocation.command, invocation.args, {
    ...invocation.options,
    env,
  });

  if (result.error) {
    throw result.error;
  }
  return resolveExitCode(result);
}

export function main(args = process.argv.slice(2)) {
  if (args.length === 0) {
    console.error(
      'Usage: node scripts/run-android.mjs <adb-reverse [port] | adb-uninstall | reinstall | gradle-task ...>'
    );
    process.exit(1);
  }

  if (args[0] === 'adb-reverse') {
    runAdbReverse(args[1]);
    return;
  }

  if (args[0] === 'adb-uninstall') {
    const appId = resolveApplicationId();
    console.log(`Uninstalling ${appId} from connected Android device...`);
    const code = runAdb(['uninstall', appId], { ignoreFailure: true });
    process.exit(code);
  }

  if (args[0] === 'reinstall') {
    const appId = resolveApplicationId();
    console.log(`Reinstalling ${appId} (clean uninstall + :app:installDebug)...`);
    runAdb(['uninstall', appId], { ignoreFailure: true });
    const code = execGradle([':app:installDebug']);
    process.exit(code);
  }

  const code = execGradle(args);
  process.exit(code);
}

const isEntrypoint =
  process.argv[1] && path.resolve(process.argv[1]) === path.resolve(__filename);
if (isEntrypoint) {
  main();
}
