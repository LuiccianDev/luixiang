import { spawnSync } from 'node:child_process';

function main() {
  const targetPath = process.argv[2];
  if (!targetPath) {
    console.error('[sign-windows] Usage: node scripts/sign-windows.mjs <binary-path>');
    process.exit(1);
  }

  const thumbprint = process.env.WINDOWS_CERT_THUMBPRINT?.trim();
  const pfxPath = process.env.WINDOWS_CERT_PFX_PATH?.trim();
  const pfxPassword = process.env.WINDOWS_CERT_PFX_PASSWORD;
  const timestampUrl =
    process.env.WINDOWS_SIGN_TIMESTAMP_URL?.trim() || 'http://timestamp.digicert.com';
  const signtoolBin = process.env.WINDOWS_SIGNTOOL_PATH?.trim() || 'signtool.exe';

  if (!thumbprint && !pfxPath) {
    console.log(
      `[sign-windows] Skipping Authenticode signing for ${targetPath} (WINDOWS_CERT_THUMBPRINT and WINDOWS_CERT_PFX_PATH are not set).`
    );
    process.exit(0);
  }

  const args = ['sign', '/fd', 'SHA256', '/tr', timestampUrl, '/td', 'SHA256'];
  if (thumbprint) {
    args.push('/sha1', thumbprint);
  } else if (pfxPath) {
    args.push('/f', pfxPath);
    if (pfxPassword) {
      args.push('/p', pfxPassword);
    }
  }
  args.push(targetPath);

  const result = spawnSync(signtoolBin, args, { stdio: 'inherit' });
  if (result.error) {
    console.error(`[sign-windows] Failed to launch ${signtoolBin}: ${result.error.message}`);
    process.exit(1);
  }
  process.exit(result.status ?? 0);
}

main();
