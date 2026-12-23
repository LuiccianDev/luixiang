# Arquitectura y Rendimiento de DeskDeck

> **Portada:** [DeskDeck README](../README.md) · **Protocolo:** [Contrato v1.2](BRIDGE_PROTOCOL.md) · **Diseño:** [`DESIGN.md`](../DESIGN.md) · **Estándares:** [`AGENTS.md`](../AGENTS.md)

Este documento describe la arquitectura en capas de **DeskDeck (Android)**, sus fronteras de aislamiento de estado, las garantías contra bloqueos en el hilo principal (ANR), la canalización de dibujo a 60 fps y la pirámide de verificación automatizada.

---

## 1. Topología por Capas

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

## 2. Aislamiento de Estado y Estrategia de Recomposición

DeskDeck maneja actualizaciones en vivo cada segundo (reloj, progreso multimedia, letras sincronizadas, medidores de 240° y gráficas) sin desencadenar tormentas de recomposición en la raíz:

| Ámbito | Flujo Observado | Frecuencia | Aislado De |
| :--- | :--- | :--- | :--- |
| `MainActivity` y `DeskDeckTheme` | `DeskViewModel.appearanceState` | Solo cambio de tema, idioma o display | Ticks de 1 s, telemetría, medios y cronómetro (`LocaleContextHelper` envuelve vía `ContextWrapper` sin recrear la `Activity`) |
| Contenedor `DeskDeckApp` y píldora del carrusel | `DeskViewModel.bridgeSettingsState` + `HostTelemetryViewModel.settingsState` | Cambios de config o estado de red | Ticks de 1 s (latencia y timestamps volátiles eliminados antes de `distinctUntilChanged`), banners y animación de desenfoque modal |
| `BridgeSettingsDialog` | `BridgeSettingsUiState` + `HostMonitorSettingsState` | Edición del usuario / ping | Ticks de 1 s; campos locales sin clave sobre `config` preservan cambios sin guardar al alternar tema Claro/Oscuro |
| `FeedbackBannerOverlay` | `DeskViewModel.feedbackBannerState` | Avisos transitorios (`ack`) | Ticks de 1 s y gestos del carrusel |
| Página activa (`DeskPageSlot`) | `DeskViewModel.uiState` / `HostTelemetryViewModel.uiState` | Vivo 1 s (filtrado por página) | Páginas fuera de pantalla (`beyondViewportPageCount = 0`) |

---

## 3. Garantías contra Bloqueos (ANR) y Consumo en Segundo Plano

1. **Preferencias Singleton, Moshi sin Reflexión y Criptografía fuera del Hilo Principal:**
   - `DeskPreferencesRepository.getInstance(context)` comparte una única instancia de DataStore y un `Moshi` perezoso basado exclusivamente en generación de código **KSP** (sin `KotlinJsonAdapterFactory` reflexivo) entre `DeskViewModel`, `HostTelemetryViewModel` y `HostMonitorService`.
   - Cada `Flow` aplica `.distinctUntilChanged().flowOn(Dispatchers.IO)` y cada escritura corre en `withContext(Dispatchers.IO)`.
   - `SecureTokenVault` ejecuta Android Keystore (`AES/GCM/NoPadding`) en `Dispatchers.IO` y almacena en memoria `(cachedCiphertext -> cachedPlaintext)` y `SecretKey`, evitando llamadas IPC redundantes al Keystore.
2. **Red con Pool Compartido y Cierre Asíncrono:**
   - `BridgeOkHttpFactory` mantiene un `sharedBaseClient` perezoso y deriva clientes por conexión con `sharedBaseClient.newBuilder()`.
   - El cierre de motores Ktor WebSocket y HTTP se despacha de forma asíncrona en `Dispatchers.IO` tanto en `DeskDeckClient.close()` como en `HostMonitorService.onDestroy()`.
   - El parseo JSON de telemetría se unifica en `HostTelemetryRepository.parseMetricsObject(JSONObject)` evitando lógica duplicada entre `DeskDeckClient` y `HostMonitorService`.
3. **Cero Despertares Inactivos y Servicio Optimizado:**
   - La batería usa un `BroadcastReceiver` registrado en `Intent.ACTION_BATTERY_CHANGED` (sin sondeo cada segundo por Binder).
   - El cronómetro de 100 ms escucha `stopwatchRunningFlow.collectLatest` en `Dispatchers.Default`, registrando **0 despertares** cuando está pausado.
   - El bucle de reloj en `DeskViewModel` observa el ciclo de vida (`setAppForeground`) y suspende sus ticks en segundo plano cuando no hay conexión activa ni temporizadores en marcha (*Focus*, *Quick Timer* o *Stay Awake*), eliminando también bucles sintéticos de telemetría offline.
   - `HostMonitorService` memoriza sus `PendingIntent` de forma perezosa, elimina el encabezado `Origin` en WebSocket y deduplica actualizaciones idénticas de la notificación persistente mediante `formatOngoingNotificationSummary` + firma previa.

---

## 4. Canalización de Dibujo en Compose y Canvas (60 fps)

- **Transición de Tema Bajo Demanda:** `DeskDeckTheme` utiliza un único `Animatable(1f)` que ejecuta una interpolación de `240 ms` únicamente cuando cambia el tema efectivo Claro/Oscuro (manteniendo `activeScheme` en el fotograma previo para evitar parpadeos de 1 frame).
- **Desenfoque y Escala Modal en Fase de Dibujo:** El fondo atenuado y `BlurEffect` (API 31+) al abrir diálogos en `DeskDeckApp` se leen exclusivamente dentro de `graphicsLayer { ... }`, logrando **0 recomposiciones** del contenedor raíz durante la animación.
- **Gráficas y Medidores sin Asignaciones por Fotograma:**
  - `UtilizationArcGauge` dibuja arcos abiertos de 240° con resortes de amortiguación crítica (`DampingRatioNoBouncy`), marca de pico >85 % y lectura en fase de dibujo desde `DrawScope.size`.
  - `CircularRingGauge` difiere la lectura de progreso animado estrictamente al bloque `Canvas`, evitando recomponer su contenido central.
  - `SparklineAreaChart` y `RealtimeTelemetryLineChartCard` memorizan `Path`, `PathEffect`, `Stroke` (vía `LocalDensity.current`) y listas de gradiente para evitar pausas de GC en actualizaciones de 1 s.
- **Jerarquías de Desplazamiento Seguras:** En retrato, `HomeOverviewPage` renderiza `LiveLyricsPanel` como un `Column` ligero de 3 líneas (evitando `LazyColumn` anidados en `verticalScroll`), mientras que el modo horizontal de dos paneles despliega la lista completa desplazable.

---

## 5. Pirámide de Verificación Automatizada

Todas las pruebas se ejecutan localmente en la JVM mediante `./gradlew :app:testDebugUnitTest` (o `npm run android:test` desde la raíz) usando JUnit 4, Robolectric (`@Config(sdk = [36])`) y Kover:

| Conjunto | Cobertura |
| :--- | :--- |
| **Pruebas Unitarias de Protocolo y Seguridad** | `BridgeProtocolUnitTest`, `LuixiangV12ProtocolTest`, `BluetoothRfcommConnectorTest`, `DeskDeckClientReconnectTest`, `HostTelemetryRepositoryTest` — validación de endpoints locales y MAC, handshake RFCOMM NDJSON, parseo de QR de 60 s, pinning TLS, backoff exponencial y contratos JSON v1.2 |
| **Pruebas de UI y Layout (Robolectric)** | `ControlDeckGridRobolectricTest`, `ControlDeckGaugeWidgetsTest`, `NetworkTelemetryGraphWidgetTest`, `LuixiangV12UiRobolectricTest`, `PagesLayoutRobolectricTest`, `DynamicControlCardIconTest` — diseño adaptable móvil/tablet, arcos 240° a 60 fps y alertas, filtrado por capacidades v1.2, flujo QR y selector de iconos |
| **Pruebas de Paridad i18n (`EN` / `ES`)** | `StringResourcesParityTest` — paridad 1:1 de las `561` claves entre `values/strings.xml` y `values-es/strings.xml`, especificadores de formato y retrocompatibilidad Moshi de `BridgeConfig` |
| **Pruebas de Regresión de Rendimiento y ANR** | `PerformanceAndAnrOptimizationTest` — repositorio singleton, caché en Keystore, cronómetro con 0 despertares en pausa, suspensión del reloj en segundo plano, cambio de idioma en vivo vía `LocaleContextHelper`, caché diario de fecha por `Locale`, deduplicación de notificaciones y preservación de edición en diálogos |
