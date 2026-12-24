# AGENTS.md — Engineering Guide for Luixiang

Architectural context, key decisions, and invariants of **Luixiang** to reason accurately about any change. For Android-specific rules, see [`app-android/AGENTS.md`](./app-android/AGENTS.md).

---

## 1. System Mental Model and Boundaries

The repository unifies two applications sharing the **DeskDeck Bridge v1.2** contract while maintaining separate toolchains:

```text
src/ (React 19 + Vite 8)  ──IPC──▶  rust-windows/ (Tauri v2 + Win32)  ◀──Bridge v1.2──▶  app-android/ (Kotlin + Compose)
                                    luixiang.exe + luixiang-mcp.exe                      DeskDeckClient + HostMonitorService
```

| Area | Purpose | Key Boundary |
| :--- | :--- | :--- |
| `src/config/` and `src/engine/` | Contracts, i18n (`src/i18n/`), pure engines, and `nativeIpc.ts` adapter | Pure logic testable in Vitest (`node` by default; `// @vitest-environment happy-dom` for DOM modules) without requiring a real `window.__TAURI__`. |
| `src/components/`, `src/hooks/`, and `src/app/` | Notch UI (7 views), Dock, 11 Settings tabs (4 sub-tabs in Connections), runtimes, and persistence | Consumes engines and IPC; heavy views (`SettingsModal`, `ClipboardStrip`) load via `React.lazy`. Automated `*.test.{ts,tsx}` tests in Vitest + `happy-dom` + React Testing Library (`src/test/setup.ts`). |
| `vite.config.ts` | Vite 8 HMR server (`127.0.0.1:3000`, `strictPort`) and `dist/` build | Feeds `npm run dev:desktop` in Tauri v2 (`import.meta.dirname`, chunks `vendor-react`/`motion`/`icons`). |
| `rust-windows/` | Native Win32 host, persistence, DPAPI, MCP, and Bridge ([`rust-windows/README.md`](./rust-windows/README.md)) | Owns all access to secrets, hardware (WASAPI/GSMTC/WMI), sockets, and Named Pipes. |
| `scripts/` | Cross-platform runners `run-tauri.mjs` and `run-android.mjs` | Tauri CLI executes `beforeDevCommand`/`beforeBuildCommand` from the root; `run-android.mjs` auto-detects `%LOCALAPPDATA%\Android\Sdk` and `adb`. |
| `docs/` | 7 cross-cutting guides covering architecture, security, Firewall/connection, IPC, DB, MCP, and release | Single source per topic to avoid duplicated or contradictory instructions. |

---

## 2. Architectural Decisions and Rationale

- **Why the overlay uses `WS_EX_NOACTIVATE` + 60 Hz hit-regions (`desktop_window.rs`):** The Notch floats above games and editors; stealing focus on hover or media control clicks would interrupt user typing. It only enables focus (`window_set_focusable`) in explicit keyboard views (`Ask AI`, `Todo`, persistent `Face Camera`, `Clipboard`) and coordinates a hover bridge between the Notch and the floating Dock.
- **Why not use `window.alert`/`confirm`/`open` or nested `<picture>`/`backdrop-blur`:** Running as a transparent non-focusable window, native browser dialogs block interactivity; inline panels are used instead. Likewise, stacking `backdrop-blur` inside `.notch-inner-clip` degrades DWM composition, and `shellStyle === 'notch'` omits outer borders to merge seamlessly with the top bezel.
- **Why the `settings` window (`960×680`) is created on demand and WebGL hibernates:** Keeping a second live WebView2 or an active WebGL2 context during silent idle consumes constant RAM/GPU. Therefore the `settings` window is destroyed on close (syncing via `settingsBridge.ts`), `LivingGlowLayer` renders in a 1/4-resolution FBO (3 planes/px without `pow()`, without subscribing to `useI18n()`), and hibernates after 10–15 s to a 2D snapshot (`204×34`).
- **Why `luixiang-mcp` is not in `externalBin` (`rust-windows/tauri.conf.json`):** `Cargo.toml` already declares both `[[bin]]` targets (`luixiang` and `luixiang-mcp`), so Tauri v2 bundles them together automatically; adding it to `externalBin` causes a WiX `ICE30` collision (`light.exe`).
- **Why `ConnectionsTab.tsx` exposes exactly 4 sub-tabs and `Ring.tsx` is retired:** Production maintains only *AI Vault*, *Android Bridge*, *MCP & Agents*, and *Activity/Audit* (no `Sandbox` simulators), while `storage.rs` retains backward-compatible deserialization of legacy fields (`ringConfig`, `open_ring`) to avoid invalidating existing `config.json` files.

---

## 3. Security Invariants (Zero-Secrets and Least Privilege)

All security modifications must align with [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md):

1. **Secrets stay outside the WebView and outside the frontend:** API keys and tokens are never entered in React or persisted in `localStorage` or `config.json`. On native desktop they are captured via `CredUI` into DPAPI (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`), read in Rust with `Zeroizing<String>` (sending Gemini only via the `x-goog-api-key` header and redacting `AIza...` in errors), and protected by **fail-closed Windows Hello** (even when attempting to disable `vaultPolicy.requireWindowsHello`).
2. **Android Bridge and MCP Server start disabled (`enabled = false`):**
   - **Bridge (`rust-windows/src/bridge_server/`):** Accepts only loopback over USB (`127.0.0.1:8765`), requires TLS 1.3 + `SHA-256` pinning over Wi-Fi LAN (Firewall rule restricted to the `Private` profile), requires a first-frame `auth` message over Bluetooth RFCOMM (`bt_rfcomm.rs`), and rejects every `Origin` header (anti-CSWSH) or `?token=` query parameter.
   - **MCP (`mcp_runtime/`):** Operates exclusively over `stdio` (`luixiang-mcp.exe`) and a private Named Pipe with a `USER_SID` DACL, 13 permissions set to `OFF` by default (`delete_clear_items` requires at least 1 read permission), Authenticode verification / *script runner* warnings, and a `120 s` approval gate cancelled by `WTS_SESSION_LOCK`.
3. **Data privacy:** Password manager clipboard formats are excluded (`CONCEALED_CLIPBOARD_FORMATS`), local paths/URLs are validated (`classify_and_validate_open_target`), and `connection_audit` records **0 bytes** of payload.

---

## 4. Verification and Design

- **Web/Desktop UI:** Follow [`DESIGN.md`](./DESIGN.md), Tailwind CSS v4 (`src/index.css`), semantic accessibility (`focus-visible`, `aria-label`, `prefers-reduced-motion`), and surgical edits without refactoring unrelated code.
- **Quality gate before closing changes:**

```powershell
# Frontend TypeScript (Vitest: node + happy-dom, auto-discovery src/**/*.test.{ts,tsx})
npm run lint
npx tsc --noEmit --noUnusedLocals --noUnusedParameters
npm run test
npm run test:coverage
npm run build

# Native Rust host (lib + luixiang_mcp)
npm run rust:check
npm run rust:test

# If app-android/ is modified (JVM/Robolectric tests)
npm run android:test
```

- **Firewall during LAN testing (`npm run dev:desktop`):** Unsigned binaries in `rust-windows\target\debug\` can generate `Action = Block` rules in Windows Defender Firewall if the prompt is dismissed. See [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md) to debug rules and clean them up when moving to MSI/NSIS.
- **Archify:** Strictly on-demand upon explicit user request; output goes to `docs/archify/`.
