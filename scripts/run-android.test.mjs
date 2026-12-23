import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { buildGradleInvocation, resolveJavaBinary } from './run-android.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

test('resolveJavaBinary prefers JAVA_HOME when java binary exists', () => {
  const expectedWin = path.join('C:\\JDK21', 'bin', 'java.exe');
  assert.equal(
    resolveJavaBinary({
      platform: 'win32',
      javaHome: '"C:\\JDK21"',
      existsFn: (p) => p === expectedWin,
    }),
    expectedWin
  );
  assert.equal(
    resolveJavaBinary({
      platform: 'win32',
      javaHome: 'C:\\Missing',
      existsFn: () => false,
    }),
    'java.exe'
  );
});

test('buildGradleInvocation executes gradle-wrapper.jar directly on Windows with shell:false', () => {
  const inv = buildGradleInvocation([':app:testDebugUnitTest'], {
    platform: 'win32',
    androidDirPath: 'C:\\repo\\app-android',
    javaHome: 'C:\\JDK21',
    existsFn: () => true,
  });

  assert.equal(inv.command, path.join('C:\\JDK21', 'bin', 'java.exe'));
  assert.equal(inv.options.shell, false);
  assert.ok(inv.args.includes('org.gradle.wrapper.GradleWrapperMain'));
  assert.equal(inv.args.at(-1), ':app:testDebugUnitTest');
});

test('buildGradleInvocation executes gradlew directly on POSIX with shell:false', () => {
  const inv = buildGradleInvocation([':app:assembleDebug'], {
    platform: 'linux',
    androidDirPath: '/repo/app-android',
  });

  assert.equal(inv.command, path.join('/repo/app-android', 'gradlew'));
  assert.deepEqual(inv.args, [':app:assembleDebug']);
  assert.equal(inv.options.shell, false);

  const src = fs.readFileSync(path.join(__dirname, 'run-android.mjs'), 'utf8');
  assert.equal(src.includes('ComSpec'), false);
  assert.equal(src.includes('cmd.exe'), false);
  assert.equal(src.includes('shell: true'), false);
});
