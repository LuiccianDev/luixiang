# AGENTS.md — Engineering Guide for DeskDeck (`app-android/`)

Architectural context, key decisions, and invariants for **Luixiang Android** (DeskDeck) within [Luixiang](../README.md) to reason accurately about any change in Kotlin, Compose, and Ktor.

---

## 1. Stack and System Model

- **Stack (`gradle/libs.versions.toml`):** Kotlin `2.4.21` (no Java sources or XML layouts), AGP `9.1.1`, Android SDK `24–36` (`compileSdk 36.1`), Jetpack Compose BOM `2024.09.00` + Material 3, Ktor `3.1.2` (OkHttp `4.10.0`), Moshi `1.15.2` + KSP `2.3.14`, DataStore `1.1.7`, CameraX `1.5.0` + ML Kit Barcode `17.3.0`, Coil `2.7.0`, Robolectric `4.16.1`.
- **Unidirectional flow (`app/src/main/java/com/luixiang/deskdeck/`):**

```text
MainActivity (appearanceState, LocaleContextHelper, ACTION_SEND)
 └── DeskDeckTheme (Animatable único 240 ms)
      └── DeskDeckApp (bridgeSettingsState + settingsState normalizado)
           └── HorizontalPager (9 páginas activas en DeskPageStateDiff)
                ├── DeskViewModel (+ coordinadores) ──▶ DeskPreferencesRepository (singleton) + SecureTokenVault
                └── HostTelemetryViewModel / HostMonitorService ──▶ HostTelemetryRepository ◀── DeskDeckClient / BluetoothRfcommConnector
```

---

## 2. Architectural Decisions and Rationale

- **Why 1 s ticks must not reach the root (`MainActivity` and `DeskDeckApp`):** The clock, telemetry, and lyric progress update every second. If `MainActivity` or `DeskDeckApp` observed the full `uiState`, every tick would recompose the entire hierarchy and cause jank. Therefore `MainActivity` only observes `appearanceState` (wrapping locale via `LocaleContextHelper` without recreating the `Activity`), `DeskDeckApp` only observes slow settings (`HostTelemetryViewModel.settingsState` strips `latencyMs` and `lastUpdatedMs` before `distinctUntilChanged`), modal blur runs in the draw phase (`graphicsLayer { ... }`), and `HorizontalPager` keeps `beyondViewportPageCount = 0`.
- **Why `HostTelemetryRepository` is the single source of truth with no offline loops:** Unifying `parseMetricsObject(JSONObject)` across `DeskDeckClient` (WebSocket/RFCOMM) and `HostMonitorService` (HTTP fallback `GET /api/metrics` after > `3.5 s` without frames) prevents divergent state and update storms. While disconnected, the app stays in local standby without generating synthetic telemetry.
- **Why DataStore, Moshi, and Keystore have strict threading and instance constraints:** Two DataStore instances targeting the same file throw at runtime, Moshi reflection (`KotlinJsonAdapterFactory`) penalizes startup/frame time, and Android Keystore IPC calls block the main thread (ANR). Therefore `DeskPreferencesRepository` is a singleton, Moshi uses KSP codegen only (`@JsonClass(generateAdapter = true)`), all reads/writes run on `Dispatchers.IO`, `SecureTokenVault` caches in memory, and `BridgeOkHttpFactory` reuses a `sharedBaseClient`.
- **Why battery and clocks suspend on events/lifecycle:** The `ACTION_BATTERY_CHANGED` `BroadcastReceiver`, `collectLatest` on the stopwatch (`0` wakeups when paused), and `setAppForeground(isForeground)` in `DeskClockAndTimersCoordinator` avoid waking the CPU in the background when there is no active connection or running timer.
- **Why `Canvas` memoizes strokes and `LiveLyricsPanel` avoids nested `LazyColumn`:** In `UtilizationArcGauge`, `CircularRingGauge`, `SparklineAreaChart`, and `RealtimeTelemetryLineChartCard`, memoizing `Path`/`Stroke`/`PathEffect` and reading animated values inside `DrawScope` eliminates per-frame allocations and sustains 60 fps. In portrait mode, `LiveLyricsPanel` uses a lightweight `Column` inside `verticalScroll` to respect Compose nested-scroll constraints.
- **Why `DeskPageId` has 10 entries while the pager renders 9:** `DeskPageId` retains `PRODUCTIVITY` for compatibility with saved preferences, while `computeActivePages` in `DeskPageStateDiff.kt` filters it out and enables the **9 1:1 synchronized pages** (`AGENTS_NOTCH` for Agents and `NOTCH_CONTROLS` for Notch and Shelf) based on `enabledCapabilities` negotiated in `hello_ack`.

---

## 3. Security, UI, and Build Invariants

- **Transport and credential security (`data/bridge/`, `data/preferences/`):**
  - The host in `../rust-windows` rejects HTTP/WS requests carrying an `Origin` header (`BrowserOriginBlocked`) or `?token=` in the URL (`QueryTokenForbidden`), and enforces TLS 1.3 + `SHA-256` pinning on Wi-Fi LAN (`BridgeEndpointValidator`). Every connection must pass pre-validation (including MAC format `AA:BB:CC:DD:EE:FF` on Bluetooth RFCOMM) and authenticate via `Authorization: Bearer <token>` or the initial `auth` frame on RFCOMM.
  - Tokens live encrypted in `SecureTokenVault` (`AES/GCM/NoPadding`)—never in plaintext, DataStore, logs, or the 60 s QR code. Local icons use **Android Photo Picker** (`PickVisualMedia`) without broad storage permissions.
- **UI, tokens, and internationalization (`EN` / `ES`):**
  - Always use `LocalDeskColors` and `MaterialTheme.colorScheme` (documented in [`DESIGN.md`](./DESIGN.md)) to preserve **Ivory Light / OLED Obsidian** calibration, with no hardcoded hex values or neon glow.
  - All user-visible strings live in `values/strings.xml` and `values-es/strings.xml` (parity verified by `StringResourcesParityTest`), keeping validators pure without `Context` (mapping `errorCode` in `DeskUiStrings.kt`), meaningful `contentDescription` values, `≥ 48.dp` touch targets, and `snake_case` `testTag` identifiers.
- **Signing protection and emulator-free verification:**
  - Leave `signingConfigs` / `signingConfig` in `app/build.gradle.kts` intact, and do not generate `local.properties` or modify keystores.
  - All automated tests run on the local JVM (`app/src/test/java/com/luixiang/deskdeck/`) using `@Config(sdk = [36])` on Robolectric classes:

```powershell
# Desde la raíz del proyecto (o .\gradlew.bat dentro de app-android/)
npm run android:test    # Pruebas JVM/Robolectric sin emulador
npm run android:build   # Compilación APK de depuración
```
