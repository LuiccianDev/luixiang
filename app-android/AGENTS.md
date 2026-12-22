# AGENTS.md — Guía de Ingeniería para DeskDeck (`app-android/`)

Contexto arquitectónico, decisiones clave e invariantes de **Luixiang Android** (DeskDeck) dentro de [Luixiang](../README.md) para razonar con precisión sobre cualquier cambio en Kotlin, Compose y Ktor.

---

## 1. Stack y Modelo del Sistema

- **Stack (`gradle/libs.versions.toml`):** Kotlin `2.4.21` (sin fuentes Java ni layouts XML), AGP `9.1.1`, Android SDK `24–36` (`compileSdk 36.1`), Jetpack Compose BOM `2024.09.00` + Material 3, Ktor `3.1.2` (OkHttp `4.10.0`), Moshi `1.15.2` + KSP `2.3.14`, DataStore `1.1.7`, CameraX `1.5.0` + ML Kit Barcode `17.3.0`, Coil `2.7.0`, Robolectric `4.16.1`.
- **Flujo unidireccional (`app/src/main/java/com/example/`):**

```text
MainActivity (appearanceState, LocaleContextHelper, ACTION_SEND)
 └── DeskDeckTheme (Animatable único 240 ms)
      └── DeskDeckApp (bridgeSettingsState + settingsState normalizado)
           └── HorizontalPager (9 páginas activas en DeskPageStateDiff)
                ├── DeskViewModel (+ coordinadores) ──▶ DeskPreferencesRepository (singleton) + SecureTokenVault
                └── HostTelemetryViewModel / HostMonitorService ──▶ HostTelemetryRepository ◀── DeskDeckClient / BluetoothRfcommConnector
```

---

## 2. Decisiones Arquitectónicas y Razonamiento

- **Por qué los ticks de 1 s no deben llegar a la raíz (`MainActivity` y `DeskDeckApp`):** El reloj, la telemetría y el progreso de letras se actualizan cada segundo. Si `MainActivity` o `DeskDeckApp` observaran `uiState` completo, cada pulso recompondría toda la jerarquía y provocaría jank. Por eso `MainActivity` solo observa `appearanceState` (envolviendo idioma vía `LocaleContextHelper` sin recrear la `Activity`), `DeskDeckApp` solo observa ajustes lentos (`HostTelemetryViewModel.settingsState` elimina `latencyMs` y `lastUpdatedMs` antes de `distinctUntilChanged`), el desenfoque modal se aplica en fase de dibujo (`graphicsLayer { ... }`), y el `HorizontalPager` mantiene `beyondViewportPageCount = 0`.
- **Por qué `HostTelemetryRepository` es fuente única y no hay bucles offline:** Unificar `parseMetricsObject(JSONObject)` entre `DeskDeckClient` (WebSocket/RFCOMM) y `HostMonitorService` (respaldo HTTP `GET /api/metrics` cuando pasan > `3.5 s` sin frames) evita estados divergentes y tormentas de actualizaciones. Sin conexión, la app queda en espera local sin generar telemetría sintética.
- **Por qué DataStore, Moshi y Keystore tienen restricciones estrictas de hilo e instancia:** Dos instancias de DataStore sobre el mismo archivo provocan excepción en runtime, la reflexión de Moshi (`KotlinJsonAdapterFactory`) penaliza arranque/frames y los IPC de Android Keystore bloquean el hilo principal (ANR). Por ello `DeskPreferencesRepository` es singleton, Moshi usa únicamente codegen KSP (`@JsonClass(generateAdapter = true)`), toda lectura/escritura corre en `Dispatchers.IO`, `SecureTokenVault` cachea en memoria y `BridgeOkHttpFactory` reutiliza un `sharedBaseClient`.
- **Por qué la batería y los relojes se suspenden por evento/ciclo de vida:** El `BroadcastReceiver` de `ACTION_BATTERY_CHANGED`, `collectLatest` en el cronómetro (`0` despertares en pausa) y `setAppForeground(isForeground)` en `DeskClockAndTimersCoordinator` evitan despertar la CPU en segundo plano cuando no hay conexión ni temporizadores activos.
- **Por qué `Canvas` memoriza trazos y `LiveLyricsPanel` evita `LazyColumn` anidado:** En `UtilizationArcGauge`, `CircularRingGauge`, `SparklineAreaChart` y `RealtimeTelemetryLineChartCard`, memorizar `Path`/`Stroke`/`PathEffect` y leer valores animados dentro de `DrawScope` elimina asignaciones por fotograma y mantiene 60 fps. En retrato, `LiveLyricsPanel` usa un `Column` ligero dentro de `verticalScroll` para no violar las restricciones de scroll anidado de Compose.
- **Por qué `DeskPageId` tiene 10 entradas pero el pager muestra 9:** `DeskPageId` conserva `PRODUCTIVITY` por compatibilidad de preferencias guardadas, mientras `computeActivePages` en `DeskPageStateDiff.kt` lo filtra y habilita las **9 páginas sincronizadas 1:1** (`AGENTS_NOTCH` para Agentes y `NOTCH_CONTROLS` para Notch y Shelf) con `enabledCapabilities` negociadas en `hello_ack`.

---

## 3. Invariantes de Seguridad, UI y Compilación

- **Seguridad de transporte y credenciales (`data/bridge/`, `data/preferences/`):**
  - El host en `../rust-windows` rechaza peticiones HTTP/WS con header `Origin` (`BrowserOriginBlocked`) o `?token=` en URL (`QueryTokenForbidden`), y exige TLS 1.3 + pinning `SHA-256` en Wi-Fi LAN (`BridgeEndpointValidator`). Toda conexión debe pasar validación previa (incluyendo formato MAC `AA:BB:CC:DD:EE:FF` en Bluetooth RFCOMM) y autenticar por `Authorization: Bearer <token>` o primer frame `auth` en RFCOMM.
  - Los tokens viven cifrados en `SecureTokenVault` (`AES/GCM/NoPadding`), nunca en texto plano, DataStore, logs ni en el QR de 60 s. Los iconos locales usan **Android Photo Picker** (`PickVisualMedia`) sin permisos amplios de almacenamiento.
- **UI, tokens e internacionalización (`EN` / `ES`):**
  - Usar siempre `LocalDeskColors` y `MaterialTheme.colorScheme` (descritos en [`DESIGN.md`](./DESIGN.md)) para mantener la calibración **Claro Ivory / Oscuro OLED**, sin hexadecimales hardcodeados ni brillo neón.
  - Todo texto visible reside en `values/strings.xml` y `values-es/strings.xml` (paridad validada por `StringResourcesParityTest`), manteniendo validadores puros sin `Context` (mapeando `errorCode` en `DeskUiStrings.kt`), `contentDescription` significativos, objetivos táctiles `≥ 48.dp` y `testTag` en `snake_case`.
- **Protección de firma y verificación sin emulador:**
  - Mantener intactos `signingConfigs` / `signingConfig` en `app/build.gradle.kts` y no generar `local.properties` ni tocar keystores.
  - Toda prueba automatizada corre en JVM local (`app/src/test/java/com/example/`) usando `@Config(sdk = [36])` en clases Robolectric:

```powershell
# Desde la raíz del proyecto (o .\gradlew.bat dentro de app-android/)
npm run android:lint    # Android Lint (con lint-baseline.xml) y ktlint
npm run android:test    # Pruebas JVM/Robolectric sin emulador
npm run android:build   # Compilación APK de depuración
```
