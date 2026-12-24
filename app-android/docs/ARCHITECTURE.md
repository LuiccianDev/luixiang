# DeskDeck Architecture and Performance

> **Home:** [DeskDeck README](../README.md) · **Protocol:** [v1.2 Contract](BRIDGE_PROTOCOL.md) · **Design:** [`DESIGN.md`](../DESIGN.md) · **Standards:** [`AGENTS.md`](../AGENTS.md)

This document describes the layered architecture of **DeskDeck (Android)**, its state-isolation boundaries, main-thread ANR prevention guarantees, 60 fps rendering pipeline, and automated verification pyramid.

---

## 1. Layered Topology

```text
┌───────────────────────────────────────────────────────────────────────────┐
│                         CAPA DE PRESENTACIÓN                              │
│                                                                           │
│  MainActivity                                                             │
│   └─ observa DeskViewModel.appearanceState (tema, AppLanguage y ventana)  │
│   └─ LocaleContextHelper.wrapActivityContext (ContextWrapper en vivo)     │
│                                                                           │
│  DeskDeckTheme                                                            │
│   └─ ColorScheme memorizado + Animatable único bajo demanda de 240 ms     │
│                                                                           │
│  DeskDeckApp                                                              │
│   ├─ observa DeskViewModel.bridgeSettingsState (cambios lentos)           │
│   ├─ observa HostTelemetryViewModel.settingsState (normalizado, sin 1 s)  │
│   ├─ desenfoque/escala modal estrictamente en graphicsLayer (fase dibujo) │
│   ├─ HorizontalPager (9 páginas 1:1 · beyondViewportPageCount = 0)        │
│   │   ├─ DeskPageSlots (DeskStatePageSlot · DashboardScreen)              │
│   │   └─ ui/pages/ (vistas modulares por página) + ui/components/         │
│   ├─ PagerBottomDock + FeedbackBannerOverlay                              │
│   └─ BridgeSettingsDialog (ConnectionTab · DeckDisplayTab · Spec · i18n)  │
└────────────────────────────────────┬──────────────────────────────────────┘
                                     │
                                     ▼
┌───────────────────────────────────────────────────────────────────────────┐
│                      CAPA DE ESTADO Y SERVICIOS                           │
│                                                                           │
│  DeskViewModel                 HostTelemetryViewModel   HostMonitorService│
│   ├─ ClockAndTimersCoordinator ├─ Bus único compartido  ├─ Primer plano   │
│   ├─ MediaAndControlsCoord.    │  HostTelemetryRepo     │  1 s WS + HTTP  │
│   ├─ DeskMacrosAndNotesCoord.  ├─ settingsState sin     ├─ Localizado vía │
│   ├─ BridgeEventHandler        │  latency/timestamp     │  LocaleContext  │
│   └─ DeskPageStateDiff (9 pág) └─ AlertThresholds       └─ Dedup notif.   │
└────────────────────────────────────┬──────────────────────────────────────┘
                                     │
                                     ▼
┌───────────────────────────────────────────────────────────────────────────┐
│                    CAPA DE DATOS, PUENTE v1.2 Y SEGURIDAD                 │
│                                                                           │
│  DeskPreferencesRepository (Singleton · DataStore IO · Moshi KSP sin ref.)│
│   └─ SecureTokenVault (Android Keystore AES-256-GCM + caché en memoria)   │
│                                                                           │
│  DeskDeckClient (Ktor WS/HTTP + BluetoothRfcommConnector · Backoff · ACK) │
│   ├─ BridgeClientModels + BridgeRestClient                                │
│   ├─ BridgeCommandPayloads + BridgeMessageParser (v1.2 + parseMetricsObj) │
│   ├─ BridgeEndpointValidator + QrPairingParser (JVM puro por errorCode)   │
│   └─ BridgeOkHttpFactory (pool compartido OkHttpClient)                   │
└───────────────────────────────────────────────────────────────────────────┘
```

---

## 2. State Isolation and Recomposition Strategy

DeskDeck processes live updates every second (clock, media progress, synced lyrics, 240° gauges, and charts) without triggering root recomposition storms:

| Scope | Observed Flow | Frequency | Isolated From |
| :--- | :--- | :--- | :--- |
| `MainActivity` and `DeskDeckTheme` | `DeskViewModel.appearanceState` | Theme, language, or display change only | 1 s ticks, telemetry, media, and stopwatch (`LocaleContextHelper` wraps via `ContextWrapper` without recreating the `Activity`) |
| `DeskDeckApp` shell and pager dock pill | `DeskViewModel.bridgeSettingsState` + `HostTelemetryViewModel.settingsState` | Config or network state changes | 1 s ticks (volatile latency and timestamps stripped before `distinctUntilChanged`), banners, and modal blur animation |
| `BridgeSettingsDialog` | `BridgeSettingsUiState` + `HostMonitorSettingsState` | User edit / ping | 1 s ticks; unkeyed local fields over `config` preserve unsaved edits when toggling Light/Dark theme |
| `FeedbackBannerOverlay` | `DeskViewModel.feedbackBannerState` | Transient notices (`ack`) | 1 s ticks and pager gestures |
| Active page (`DeskPageSlot`) | `DeskViewModel.uiState` / `HostTelemetryViewModel.uiState` | Live 1 s (filtered per page) | Off-screen pages (`beyondViewportPageCount = 0`) |

---

## 3. ANR Prevention and Background Efficiency

1. **Singleton Preferences, Reflection-Free Moshi, and Off-Main Cryptography:**
   - `DeskPreferencesRepository.getInstance(context)` shares a single DataStore instance and a lazy `Moshi` backed exclusively by **KSP** codegen (no reflective `KotlinJsonAdapterFactory`) across `DeskViewModel`, `HostTelemetryViewModel`, and `HostMonitorService`.
   - Every `Flow` applies `.distinctUntilChanged().flowOn(Dispatchers.IO)` and every write runs inside `withContext(Dispatchers.IO)`.
   - `SecureTokenVault` executes Android Keystore (`AES/GCM/NoPadding`) on `Dispatchers.IO` and caches `(cachedCiphertext -> cachedPlaintext)` and `SecretKey` in memory, avoiding redundant Keystore IPC calls.
2. **Pooled Networking and Asynchronous Teardown:**
   - `BridgeOkHttpFactory` keeps a lazy `sharedBaseClient` and derives per-connection clients via `sharedBaseClient.newBuilder()`.
   - Closing Ktor WebSocket and HTTP engines is dispatched asynchronously on `Dispatchers.IO` in both `DeskDeckClient.close()` and `HostMonitorService.onDestroy()`.
   - Telemetry JSON parsing is unified in `HostTelemetryRepository.parseMetricsObject(JSONObject)` to eliminate duplicate logic between `DeskDeckClient` and `HostMonitorService`.
3. **Zero Idle Wakeups and Optimized Foreground Service:**
   - Battery reporting uses a `BroadcastReceiver` registered for `Intent.ACTION_BATTERY_CHANGED` (no per-second Binder polling).
   - The 100 ms stopwatch collects `stopwatchRunningFlow.collectLatest` on `Dispatchers.Default`, producing **0 wakeups** while paused.
   - The clock loop in `DeskViewModel` observes the lifecycle (`setAppForeground`) and suspends ticks in the background whenever there is no active connection or running timer (*Focus*, *Quick Timer*, or *Stay Awake*), and there are no synthetic offline telemetry loops.
   - `HostMonitorService` lazily memoizes its `PendingIntent` instances, strips the `Origin` header on WebSocket requests, and deduplicates identical persistent notification updates via `formatOngoingNotificationSummary` + previous signature.

---

## 4. Compose and Canvas Rendering Pipeline (60 fps)

- **On-Demand Theme Transition:** `DeskDeckTheme` uses a single `Animatable(1f)` that runs a `240 ms` interpolation only when the effective Light/Dark theme changes (retaining `activeScheme` on the previous frame to prevent 1-frame flicker).
- **Draw-Phase Modal Blur and Scale:** Backdrop dimming and `BlurEffect` (API 31+) when opening dialogs in `DeskDeckApp` are read strictly inside `graphicsLayer { ... }`, achieving **0 recompositions** of the root container during the animation.
- **Allocation-Free Charts and Gauges:**
  - `UtilizationArcGauge` renders open 240° arcs with critically damped springs (`DampingRatioNoBouncy`), a >85 % peak tick, and draw-phase reads sized from `DrawScope.size`.
  - `CircularRingGauge` defers animated progress reads strictly to the `Canvas` block, avoiding recomposition of its centered content.
  - `SparklineAreaChart` and `RealtimeTelemetryLineChartCard` memoize `Path`, `PathEffect`, `Stroke` (via `LocalDensity.current`), and gradient stop lists to avoid GC pauses on 1 s updates.
- **Safe Scroll Hierarchies:** In portrait mode, `HomeOverviewPage` renders `LiveLyricsPanel` as a lightweight 3-line `Column` (avoiding nested `LazyColumn` inside `verticalScroll`), while the two-pane landscape layout displays the full scrollable list.

---

## 5. Automated Verification Pyramid

All tests run locally on the JVM via `./gradlew :app:testDebugUnitTest` (or `npm run android:test` from the repository root) using JUnit 4, Robolectric (`@Config(sdk = [36])`), and Kover:

| Suite | Coverage |
| :--- | :--- |
| **Protocol & Security Unit Tests** | `BridgeProtocolUnitTest`, `LuixiangV12ProtocolTest`, `BluetoothRfcommConnectorTest`, `DeskDeckClientReconnectTest`, `HostTelemetryRepositoryTest` — local endpoint and MAC validation, RFCOMM NDJSON handshake, 60 s QR parsing, TLS pinning, exponential backoff, and v1.2 JSON contracts |
| **UI & Layout Tests (Robolectric)** | `ControlDeckGridRobolectricTest`, `ControlDeckGaugeWidgetsTest`, `NetworkTelemetryGraphWidgetTest`, `LuixiangV12UiRobolectricTest`, `PagesLayoutRobolectricTest`, `DynamicControlCardIconTest` — adaptive phone/tablet layout, 60 fps 240° arcs and alerts, v1.2 capability filtering, QR flow, and icon picker |
| **i18n Parity Tests (`EN` / `ES`)** | `StringResourcesParityTest` — 1:1 parity of the `561` keys between `values/strings.xml` and `values-es/strings.xml`, format specifiers, and Moshi backwards compatibility for `BridgeConfig` |
| **Performance & ANR Regression Tests** | `PerformanceAndAnrOptimizationTest` — singleton repository, Keystore cache, zero-wakeup paused stopwatch, background clock suspension, live locale switching via `LocaleContextHelper`, per-`Locale` daily date cache, notification deduplication, and dialog draft preservation |
