<div align="center">

# DeskDeck (`app-android/`)

**Consola t&aacute;ctil de escritorio para Android, telemetr&iacute;a 60 fps y puente v1.2 con Luixiang Notch**

[![Kotlin](https://img.shields.io/badge/Kotlin-2.4.21-7F52FF?style=flat-square&logo=kotlin&logoColor=white)](https://kotlinlang.org)
[![Jetpack Compose](https://img.shields.io/badge/Jetpack%20Compose-Material%203-6D4CD4?style=flat-square&logo=jetpackcompose&logoColor=white)](https://developer.android.com/compose)
[![Android SDK](https://img.shields.io/badge/Android-SDK%2024%E2%80%9336-1F7A68?style=flat-square&logo=android&logoColor=white)](https://developer.android.com)
[![Protocolo](https://img.shields.io/badge/Puente-Protocolo%20v1.2-6D4CD4?style=flat-square)](docs/BRIDGE_PROTOCOL.md)

[Monorepo Ra&iacute;z](../README.md) &middot; [Capacidades y P&aacute;ginas](#capacidades-y-8-p%C3%A1ginas-sincronizadas) &middot; [Arquitectura](#arquitectura) &middot; [Transportes](#transportes-y-enlace-con-windows) &middot; [Seguridad](#seguridad-en-android) &middot; [Compilaci&oacute;n y Pruebas](#compilaci%C3%B3n-y-pruebas) &middot; [Documentaci&oacute;n](#documentaci%C3%B3n)

</div>

---

**DeskDeck** es el cliente compañero Android del [**monorepo Luixiang**](../README.md), desarrollado en **Kotlin `2.4.21`**, **AGP `9.1.1`**, **Jetpack Compose (Material 3)** y **Ktor `3.1.2`**.

Cuando no hay PC conectado, opera en modo local en espera (reloj, notas locales, temporizadores y cronómetro con cero despertares en reposo); al enlazarse con `../rust-windows/`, sincroniza telemetría en vivo cada 1 s, audio WASAPI, letras, controles del Notch y aprobaciones de agentes IA mediante el protocolo **v1.2**.

---

## Capacidades y 8 Páginas Sincronizadas

`DeskPageStateDiff.kt` publica **8 páginas activas sincronizadas** en el `HorizontalPager` (el enum `DeskPageId` conserva `PRODUCTIVITY` como 9º valor filtrado del pager):

| # | `DeskPageId` | Página | Función principal |
| :-: | :--- | :--- | :--- |
| 1 | `HOME` | **Desk Overview** | Reloj digital, reproductor multimedia compacto y salud rápida del hardware. |
| 2 | `MUSIC` | **Now Playing** | Carátula, controles de reproducción, selector de salida y letras sincronizadas en vivo (`media_lyrics`). |
| 3 | `TELEMETRY_DASHBOARD` | **Live Charts** | Medidores de arco **240°** a 60 fps (CPU, RAM, GPU) con marca >85 %, gráficas históricas y umbrales (`system_stats`). |
| 4 | `DECK_GAUGES` | **Control Deck** | Perfiles de macros (*Work*, *Gaming*, *Streaming*) y acuses `ack` correlacionados (`action`). |
| 5 | `PC_CONTROLS` | **PC Controls & Audio** | Mezclador WASAPI por aplicación, nivel/silencio de micrófono (`audio_mixer`), brillo y acciones de energía. |
| 6 | `AGENTS_NOTCH` | **Agents & Notch** | Tarjetas en vivo para aprobar/rechazar herramientas MCP (`agents_mirror`), acciones del Notch (`notch_controls`) y recepción desde **Compartir (`ACTION_SEND`)** → Estante. |
| 7 | `STAY_AWAKE` | **Stay Awake** | Dial Keep-Awake y temporizador Pomodoro sincronizados (`stay_awake_pomodoro`). |
| 8 | `NOTES` | **Notes** | Notas rápidas fijadas y sincronizadas bidireccionalmente con SQLite en Windows (`notes_sync`). |

Además integra dual theme calibrado (**Claro Ivory** y **Oscuro OLED**) con cambio de idioma en vivo (**Sistema / English / Español**) sin recrear `MainActivity`.

---

## Arquitectura

```text
app/src/main/java/com/example/
├── MainActivity.kt        # Edge-to-edge, ACTION_SEND -> Estante y wrapper Locale sin recrear Activity
├── ui/                    # DeskDeckTheme (240 ms), DeskDeckApp (pager), pages/, components/, modals/
├── viewmodel/             # DeskViewModel (+ coordinadores Clock/Media/Macros/BridgeEvent/PageDiff) + HostTelemetryViewModel
├── service/               # HostMonitorService (primer plano 1 s WS + respaldo GET /api/metrics)
└── data/
    ├── bridge/            # DeskDeckClient, BluetoothRfcommConnector, BridgeCommandPayloads, BridgeMessageParser,
    │                      # BridgeEndpointValidator, BridgeOkHttpFactory, BridgeRestClient, QrPairingParser, ReconnectStrategy
    ├── model/             # Modelos @Immutable y enums (ConnectionMode, DeskPageId, BridgeCapabilities)
    ├── preferences/       # DeskPreferencesRepository (DataStore singleton) + SecureTokenVault (Keystore)
    ├── storage/           # CustomIconStorage (Photo Picker)
    └── telemetry/         # HostTelemetryRepository (bus único 1 s + parseMetricsObject)
```

---

## Transportes y Enlace con Windows

DeskDeck negocia automáticamente sus **7 capacidades v1.2** en `hello` / `hello_ack` sobre 3 transportes:

| Transporte | Modo en Android | Enlace y uso |
| :--- | :--- | :--- |
| **USB (`adb reverse`)** | `USB_ADB` | `127.0.0.1:8765` (`ws://` + `http://`) por túnel USB. Recomendado; no toca Firewall. |
| **Wi-Fi LAN (Opt-in)** | `WIFI_LAN` | `wss://<IP-LAN>:8765/ws` + `https://.../api/*` con pinning `SHA-256` vía QR efímero de 60 s. |
| **Bluetooth RFCOMM** | `BLUETOOTH_RFCOMM` | `BluetoothSocket` SPP (`94f39d29-7d6d-437d-973b-fba39e49d4ee`), NDJSON y auth en primer frame. |

> [!NOTE]
> Para configurar el **Firewall de Windows en perfil Privado (TCP 8765)** en modo Wi-Fi LAN, reglas de desarrollo o diagnóstico de red, consulta la guía única en [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md).

---

## Seguridad en Android

- **Solo red local (`BridgeEndpointValidator`):** bloquea IPs públicas y dominios externos antes de abrir sockets; en `USB_ADB` solo loopback, en `WIFI_LAN` solo RFC 1918 / `169.254.*` / `*.local`, y en `BLUETOOTH_RFCOMM` valida MAC `AA:BB:CC:DD:EE:FF`.
- **Anti-CSWSH y sin secretos en URL:** Ktor/OkHttp nunca envían header `Origin` ni tokens en query strings (`?token=...`). Autentica mediante `Authorization: Bearer <token>` (o frame inicial `{"type":"auth","token":"..."}` en Bluetooth).
- **TLS 1.3 + Pinning `SHA-256` obligatorio en Wi-Fi:** `BridgeOkHttpFactory` rechaza conexiones LAN sin cifrar o cuyo certificado no coincida con la huella del QR de 60 s (el QR nunca contiene el token).
- **Custodia por hardware (`SecureTokenVault`):** el Bearer token se cifra con **Android Keystore (`AES/GCM/NoPadding`)** en `Dispatchers.IO` con caché en memoria, sin escribir secretos en claro en DataStore ni logs.
- **Privacidad de archivos:** la selección de iconos personalizados usa el **Android Photo Picker** nativo sin solicitar permisos amplios de almacenamiento.

---

## Compilación y Pruebas

**Requisitos:** JDK 11+ (probado con JDK 21), Android SDK 36 (`minSdk 24`, `targetSdk 36`, `compileSdk 36.1`) y Gradle Wrapper `9.3.1`.

```powershell
# Desde la raíz del monorepo (auto-detecta ANDROID_HOME y adb)
npm run android:test          # 107 pruebas unitarias y Robolectric en JVM (17 suites, sin emulador)
npm run android:build         # Compila APK debug (requiere debug.keystore local o Android Studio)
npm run android:adb-reverse   # Crea túnel USB adb reverse tcp:8765 tcp:8765

# Directamente dentro de app-android/
.\gradlew.bat :app:testDebugUnitTest   # Windows PowerShell / CMD
./gradlew :app:testDebugUnitTest       # POSIX / macOS / Linux
```

---

## Documentación

| Documento | Contenido |
| :--- | :--- |
| [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | Topología MVVM, aislamiento de recomposición por vista, prevención de ANR y Canvas a 60 fps. |
| [`docs/BRIDGE_PROTOCOL.md`](./docs/BRIDGE_PROTOCOL.md) | **Contrato técnico v1.2:** REST, WebSocket `/ws`, Bluetooth RFCOMM NDJSON, esquema QR, comandos y eventos. |
| [`DESIGN.md`](./DESIGN.md) | Sistema visual **Claro Ivory / Oscuro OLED**, vidrio en 3 niveles, tipografía y física de movimiento. |
| [`AGENTS.md`](./AGENTS.md) | Modelo de estado, invariantes de rendimiento/seguridad y estándares de prueba en Compose/Ktor. |
| [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md) | Configuración de Firewall Privado en Windows y pasos de conexión PC ↔ Android. |
| [`../README.md`](../README.md) | Portada general del monorepo **Luixiang**. |
