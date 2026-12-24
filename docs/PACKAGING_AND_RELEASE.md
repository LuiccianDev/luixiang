# PACKAGING_AND_RELEASE.md — Windows Packaging, Authenticode Signing, and Release

Official guide for building, packaging, signing, and distributing **Luixiang Desktop Notch Studio** (**v0.1.0**) on **Windows 10 / 11**, ensuring the main executable (`luixiang.exe`) and the MCP helper (`luixiang-mcp.exe`) install together deterministically without Firewall or SmartScreen friction.

---

## 1. Installed Package Layout on Windows

`rust-windows/Cargo.toml` declares both binaries (`luixiang` and `luixiang-mcp`), so Tauri v2 automatically bundles them into the same install directory and `resolve_mcp_helper_path()` (`mcp_client_config.rs`) always locates its sibling `luixiang-mcp.exe`:

### Per-User Install — NSIS (`installMode: "currentUser"`, no UAC elevation)
```text
%LOCALAPPDATA%\Programs\Luixiang Notch\
├── luixiang.exe              # Main application (Tauri v2 + Win32 + Bridge + MCP + IPC host)
├── luixiang-mcp.exe          # Lightweight stdio / --hook-approve helper (JSON-RPC 2.0 ↔ per-SID Named Pipe)
└── uninstall.exe             # Clean uninstaller registered in per-user Installed Apps
```

### Enterprise / System Install — WiX MSI (`es-ES` and `en-US`)
```text
%ProgramFiles%\Luixiang Notch\
├── luixiang.exe
└── luixiang-mcp.exe          # Managed by Windows Installer (fixed upgradeCode 7d3e94c2-8b6a-4f41-9d8c-2f5c1e8b4a10)
```

> **Important Tauri v2 / WiX note:** Do not add `"externalBin"` for `luixiang-mcp` in `rust-windows/tauri.conf.json`. Because it is declared as a `[[bin]]` in `Cargo.toml`, Tauri already includes it in the installer; duplicating it in `externalBin` triggers `LGHT0204: ICE30` in WiX (`light.exe`).

> **Data preservation across upgrades and uninstalls:** Neither the MSI installer nor the NSIS uninstaller deletes `%APPDATA%\Luixiang\config.json`, `%LOCALAPPDATA%\Luixiang\luixiang.db`, `%LOCALAPPDATA%\Luixiang\certs\lan-bridge.key.dpapi`, or the Windows Credential Manager slots (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`).

---

## 2. Production Build and Installer Generation (MSI / NSIS)

From the repository root (`luixiang`):

```powershell
# 1. Pre-build quality gate (types + TS tests + Rust tests)
npm ci
npm run lint
npm run test
npm run rust:test

# 2. Build native Windows installers (automatically runs "npm run build" first)
npm run build:msi        # Builds WiX MSI installers only (es-ES and en-US)
npm run build:nsis       # Builds NSIS installer only (Spanish / English selector)
npm run build:installer  # Builds both packages (MSI + NSIS) in a single run
```

### Generated Artifacts

- **WiX MSI (Spanish):** `rust-windows/target/release/bundle/msi/Luixiang Notch_0.1.0_x64_es-ES.msi`
- **WiX MSI (English):** `rust-windows/target/release/bundle/msi/Luixiang Notch_0.1.0_x64_en-US.msi`
- **NSIS Setup (interactive Spanish / English selector, `currentUser`, `lzma` compression):** `rust-windows/target/release/bundle/nsis/Luixiang Notch_0.1.0_x64-setup.exe`

### Manual Standalone Binary Build (`--release`)

```powershell
cd rust-windows
cargo test --release
cargo build --release --bins
```

### Active Release Optimization Profile in `rust-windows/Cargo.toml`
```toml
[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
strip = "symbols"
panic = "abort"
```

---

## 3. Authenticode Code Signing (Why It Matters for Public Distribution)

Signing `luixiang.exe`, `luixiang-mcp.exe`, and the `.msi` / `-setup.exe` installers with a **Code Signing (OV/EV or Azure Trusted Signing)** certificate serves two purposes:

1. **Prevents Windows SmartScreen warnings** when distributing to end users.
2. **Enables full Authenticode verification in MCP:** `luixiang.exe` uses `WinVerifyTrust` to validate the digital signature of client processes connecting to the Named Pipe and explicitly warns on unsigned binaries or *script runners* (`node.exe`, `python.exe`).

```powershell
# Automatic signing during `npm run build:installer` via `bundle.windows.signCommand`
# (`scripts/sign-windows.mjs`). When variables are unset, signing is cleanly skipped
# locally; in CI/release it is enforced with `REQUIRE_WINDOWS_SIGNING=1`
# (fail-closed with strict `resolveExitCode`).
$env:WINDOWS_CERT_THUMBPRINT = "<CERT_THUMBPRINT>"
# Alternative using a PFX file:
# $env:WINDOWS_CERT_PFX_PATH = "C:\path\to\certificate.pfx"
# $env:WINDOWS_CERT_PFX_PASSWORD = "<PFX_PASSWORD>"
# Optional:
# $env:WINDOWS_SIGN_TIMESTAMP_URL = "http://timestamp.digicert.com"
# $env:WINDOWS_SIGNTOOL_PATH = "signtool.exe"
npm run build:installer

# Manual signing example with signtool.exe and RFC 3161 timestamp
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 `
  /sha1 <CERT_THUMBPRINT> `
  rust-windows\target\release\luixiang.exe `
  rust-windows\target\release\luixiang-mcp.exe `
  "rust-windows\target\release\bundle\msi\Luixiang Notch_0.1.0_x64_es-ES.msi" `
  "rust-windows\target\release\bundle\msi\Luixiang Notch_0.1.0_x64_en-US.msi" `
  "rust-windows\target\release\bundle\nsis\Luixiang Notch_0.1.0_x64-setup.exe"
```

### Android Production Signing and Packaging (DeskDeck)

Fast local builds signed with `debugConfig` use the `local-release` scripts:

```powershell
npm run android:build-local-release    # :app:assembleLocalRelease (signed with debug.keystore)
npm run android:install-local-release  # :app:installLocalRelease (local device testing)
```

To produce signed production artifacts (`release`), set the keystore environment variables (`app-android/app/build.gradle.kts`, alias `upload`):

```powershell
$env:KEYSTORE_PATH = "C:\path\to\my-upload-key.jks"
$env:STORE_PASSWORD = "<STORE_PASSWORD>"
$env:KEY_PASSWORD = "<KEY_PASSWORD>"

npm run android:build-release   # :app:assembleRelease (signed production APK)
npm run android:bundle-release  # :app:bundleRelease (signed AAB for Google Play)
```

---

## 4. Windows Firewall Rules (Private Network Only and Opt-in)

- **USB mode (`adb reverse`, default):** **Requires no Firewall rule**, since it listens exclusively on loopback (`127.0.0.1:8765`).
- **Bluetooth RFCOMM mode (SPP):** **Requires no Firewall rules or TCP ports** (`AF_BTH`/`BTHPROTO_RFCOMM`).
- **Wi-Fi LAN mode (`wss://`, opt-in):** Create an inbound rule restricted **solely to the Private Network profile (`Private`)** for the installed `luixiang.exe` binary on TCP `8765`. **Never open the `Public` profile.** (`bridge_firewall_status` in `ipc/bridge_cmds.rs` automatically verifies that the rule does not include `Public` and formats the PowerShell command with safe single quotes). The WiX MSI installer (`rust-windows/wix/firewall.wxs`, with `Directory="SystemFolder"`) automatically manages the `Luixiang Android Bridge (LAN Privada TLS)` rule on install and uninstall; the `currentUser` NSIS hook (`rust-windows/nsis/hooks.nsh`) does not invoke `netsh add rule` without elevated privileges and leaves user data untouched. See [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md) for troubleshooting and development rules.

```powershell
# Safe rule for NSIS currentUser installs (adjust path to $env:ProgramFiles if installed via MSI)
New-NetFirewallRule `
  -DisplayName "Luixiang Android Bridge (LAN Privada TLS)" `
  -Direction Inbound `
  -Program "$env:LOCALAPPDATA\Programs\Luixiang Notch\luixiang.exe" `
  -Protocol TCP `
  -LocalPort 8765 `
  -Profile Private `
  -Action Allow
```

---

## 5. Autostart and Service Lifecycle

1. **Start with Windows (opt-in):** registered under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` without Administrator privileges (`asInvoker`).
2. **Strict opt-in state on startup (`main.rs`):**
   - Android Bridge opens `0` sockets unless `android_bridge.enabled == true` **and** `android_bridge.auto_start_with_notch == true`.
   - The MCP server creates `0` Named Pipe instances unless `mcp_server.enabled == true`.
   - When exiting from the tray menu (`Quit Luixiang` / `Salir de Luixiang`), `StayAwakeManager` (restoring `ES_CONTINUOUS`), `MediaServiceHandle`, `McpServerManager`, `BridgeServerManager`, the click-through tracker, and the `RegisterHotKey` thread all shut down cleanly.

---

## 6. Windows Pre-Release Checklist

- [ ] `npm run check:release`, `npm run verify:contracts`, `npm run lint`, `npx tsc --noEmit --noUnusedLocals --noUnusedParameters`, `npm run test`, `npm run rust:test`, and `npm run android:test` pass (or all jobs in [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) pass).
- [ ] `npm run build:installer` produces `.msi` (`es-ES` and `en-US`) and `-setup.exe` (NSIS) without errors.
- [ ] NSIS installer tested on a standard account without UAC elevation, verifying both `luixiang.exe` and `luixiang-mcp.exe` are installed together and cleanly uninstalled via Windows Settings.
- [ ] Binaries and installers signed and verified with `signtool verify /pa` (for external distribution).
- [ ] Firewall rule verified on the `Private` profile only (blocked on `Public`).
- [ ] Upgrading `v0.1.0 -> v0.1.x` preserves `config.json`, `luixiang.db`, DPAPI certificates, and credentials without requiring reconfiguration.
- [ ] Security and connectivity controls from [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md) and [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md) verified.

---

## 7. CI/CD Automation and GitHub Actions Releases

The repository centralizes multi-stack verification and tag publishing in `.github/workflows/` together with `scripts/release.mjs`:

| Workflow / Script | Trigger | Purpose |
| :--- | :--- | :--- |
| [`.github/workflows/pr-governance.yml`](../.github/workflows/pr-governance.yml) | `pull_request` | Validates semantic titles (*Conventional Commits*) via `Semantic PR Title`. |
| [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) | `push` (`master`), `pull_request`, `workflow_call`, `schedule` | Filters affected paths and runs the unified `Manifests, Scripts & Contracts` job (`node --check`, `node --test scripts/*.test.mjs`, `npm run verify:contracts`), TypeScript (strict `tsc`, `test`, `build`), Rust (`windows-latest`, `windows-ci` cache), and Android (`testDebugUnitTest`), consolidating into `CI Gate`. |
| [`.github/workflows/codeql.yml`](../.github/workflows/codeql.yml) | `push`/`pull_request` (`master`), `schedule` | Static CodeQL analysis over `javascript-typescript` and `actions` on the public repository. |
| [`.github/workflows/bump-release.yml`](../.github/workflows/bump-release.yml) | `workflow_dispatch` | Syncs version and `CHANGELOG.md` via `scripts/release.mjs --set-version` (restricted to `refs/heads/master`), validates contracts (`npm run verify:contracts`), opens a `release/vX.Y.Z` PR, and runs `ci.yml` (`dry_run` also runs the local TypeScript suite). |
| [`.github/workflows/release.yml`](../.github/workflows/release.yml) | `push` tag `vX.Y.Z`, `workflow_dispatch` | Verifies tag/manifest/changelog parity against `refs/tags/` and immutable `commit_sha` (`--expect-tag`), fails closed when reusing a passing `ci.yml` run for the same SHA on `origin/master` (or runs `verify-ci` if none exists or `force_full_ci: true`, checked by `release-gate`), runs in `environment: release`, builds MSI/NSIS in a single step (`shared-key: windows-release`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=4`) and APK (fails closed if Android signing secrets are missing unless `allow_unsigned_prerelease: true`), generates `SHA256SUMS.txt` (without `--clobber`), attests SLSA provenance, and publishes the GitHub Release. |

### Local Validation of Manifests and Release Notes

```powershell
# Verifies version parity across package.json, Cargo.toml, tauri.conf.json, and build.gradle.kts,
# plus the WiX invariant (luixiang-mcp excluded from bundle.externalBin)
npm run check:release

# Validates a candidate tag against manifests and CHANGELOG.md
node scripts/release.mjs --check --expect-tag v0.1.0
```
