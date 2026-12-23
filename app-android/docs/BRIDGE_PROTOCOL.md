# Contrato del Puente DeskDeck (Protocolo v1.2)

> **Portada:** [DeskDeck README](../README.md) · **Conexión y Firewall Windows:** [Guía de Conexión](../../docs/ANDROID_CONNECTION_GUIDE.md) · **Arquitectura:** [Arquitectura y Rendimiento](ARCHITECTURE.md)

Esta especificación define el contrato exacto de comunicación entre **DeskDeck Android** (`app-android/`, Kotlin + Jetpack Compose + Material 3 + Ktor) y **Luixiang Desktop Notch Studio (`../../rust-windows`, protocolo v1.2)**, así como cualquier servidor local compatible con v1.2.

---

## 1. Transporte, Seguridad y Privacidad

| Parámetro | Modo USB (`USB_ADB` — Recomendado) | Modo Wi-Fi LAN (`WIFI_LAN` — Opt-In) | Modo Bluetooth (`BLUETOOTH_RFCOMM` — SPP) |
| :--- | :--- | :--- | :--- |
| **Hosts / Identificador** | `127.0.0.1`, `localhost` (`adb reverse`) | Privados RFC 1918 (`10.*`, `172.16–31.*`, `192.168.*`), `169.254.*` o `*.local` | MAC Bluetooth emparejada (`AA:BB:CC:DD:EE:FF`) + UUID `94f39d29-7d6d-437d-973b-fba39e49d4ee` |
| **Puerto / Servicio** | `8765` (`adb reverse tcp:8765 tcp:8765`) | `8765` (mDNS `_luixiang._tcp.local`) | SDP `"Luixiang DeskDeck Bridge v1.2"` (`AF_BTH` / `BTHPROTO_RFCOMM`) |
| **Canal en vivo** | `ws://127.0.0.1:8765/ws` | **TLS 1.3 obligatorio:** `wss://<host>:8765/ws` (`max_message_size = 512 KiB`, `max_frame_size = 128 KiB`) | NDJSON delimitado por `\n` (máx. **`512 KiB`/línea** en `readBoundedLine`) |
| **URL base REST** | `http://127.0.0.1:8765/api/*` | **TLS 1.3 obligatorio:** `https://<host>:8765/api/*` | No aplica (todo fluye por el stream RFCOMM) |
| **Autenticación** | `Authorization: Bearer <token>` | `Authorization: Bearer <token>` + **Pin `SHA-256` del certificado** | Primer frame `{"type":"auth","token":"..."}` → `auth_ack` (`5 s` timeout) |
| **Almacenamiento Android** | Android Keystore `AES-256-GCM` (`SecureTokenVault`) | Android Keystore `AES-256-GCM` (`SecureTokenVault`) | Android Keystore `AES-256-GCM` (`SecureTokenVault`) |

### Handshake de Bluetooth Classic RFCOMM (SPP)

Implementado de forma simétrica en `BluetoothRfcommConnector.kt` y `../../rust-windows/src/bridge_server/bt_rfcomm.rs`:

1. **Cliente → Host (primer frame NDJSON, límite `5 s`):**
   ```json
   { "type": "auth", "token": "<bearer_token>" }
   ```
2. **Host → Cliente (comparación constante contra bóveda DPAPI):**
   ```json
   { "type": "auth_ack", "ok": true, "protocolVersion": "1.2", "bindMode": "bluetooth_rfcomm", "timestampMs": 1765090000000 }
   ```
   En caso de error devuelve `ok: false` con `error` en `INVALID_AUTH_JSON | UNAUTHORIZED` (o cierra tras timeout `BT_AUTH_TIMEOUT`).
3. **Saludo v1.2 y latido:** Tras `auth_ack` positivo, `DeskDeckClient` envía `hello` y mantiene heartbeat `{"type":"ping"}` ↔ `{"type":"pong"}` cada `15 s`. El host admite hasta `4` clientes RFCOMM concurrentes.

### Reglas Obligatorias Cliente y Host

1. **Sin encabezado `Origin`:** Las peticiones Ktor/OkHttp de Android (tanto en `DeskDeckClient` como en `HostMonitorService`) nunca envían `Origin` (`BrowserOriginBlocked`), previniendo ataques CSWSH.
2. **Sin credenciales en URL:** Los tokens jamás viajan en parámetros de consulta (`?token=...` → `QueryTokenForbidden`). Se autentica exclusivamente mediante `Authorization: Bearer <token>`.
3. **TLS Pinning estricto en Wi-Fi LAN:** Todo tráfico LAN sin cifrar o sin huella `SHA-256` válida de 64 caracteres hexadecimales queda bloqueado en `BridgeEndpointValidator` y `BridgeOkHttpFactory` (sin redirecciones, con interceptor de red, filtro `Dns` local-only y verificación `leaf.checkValidity()`). El emparejamiento `WifiLanWss` exige y consume de forma atómica una sesión QR efímera de un solo uso (`60 s`), con tope de `16` dispositivos emparejados. En modo `BLUETOOTH_RFCOMM` se bloquea todo fallback HTTP/REST y la vista previa de `DeskDeckClient` desactiva REST (`allowRestWhenPreview = false`).
4. **Auditoría sin payload, carátulas y portapapeles seguro:** Elementos sensibles marcados por gestores de contraseñas no se reenvían a Android y los registros del host almacenan únicamente metadatos (`0` bytes de carga). `ArtworkModelResolver.kt` acepta solo URIs `data:image/(png|jpeg|jpg|webp);base64,...` de hasta `256 KiB` decodificados (rechazando `https://`, `http://`, `file://` y `content://`), alineado con el tope de portada del host (`192 KiB` / `~256 KiB` Base64). La excepción de emulador `10.0.2.2` está limitada a `src/debug/res/xml/network_security_config.xml`.

### Esquema del Código QR Temporal (60 segundos · Wi-Fi LAN)

```json
{
  "v": "1.2",
  "sessionId": "pair-1001",
  "host": "192.168.1.42",
  "port": 8765,
  "service": "_luixiang._tcp.local",
  "certSha256": "9E:4A:1C:7B:...",
  "vaultSlot": "luixiang/deskdeck_bridge_token",
  "expiresInSec": 60
}
```

> [!IMPORTANT]
> El código QR **nunca** transporta el Bearer token en texto plano; solo incluye dirección local, puerto, identificador de sesión efímero, ranura de bóveda y huella TLS `SHA-256`.

---

## 2. Saludo Inicial (`hello` / `hello_ack`), Capacidades y Reconexión

```text
DeskDeck Android                                      Luixiang Notch Host (v1.2)
       │                                                           │
       │──── WS /ws (Authorization: Bearer <token>) ──────────────►│
       │──── {"type":"hello","protocolVersion":"1.2","capabilities":[...]} ─►│
       │                                                           │
       │◄─── {"type":"hello_ack","protocolVersion":"1.2","enabledCapabilities":[...]}
       │◄─── Instantáneas iniciales: system, audio, media, notes_sync, stay_awake
       │                                                           │
       │──── Comando saliente  {"type":"...","requestId":"a1b2c3d4e5f6"} ───►│
       │◄─── Acuse correlado   {"type":"ack","requestId":"a1b2c3d4e5f6","ok":true}
```

### `hello` (Android → Host)

```json
{
  "type": "hello",
  "requestId": "a1b2c3d4e5f6",
  "client": "DeskDeck-Android",
  "protocolVersion": "1.2",
  "mode": "USB_ADB",
  "capabilities": [
    "system_stats",
    "media_lyrics",
    "audio_mixer",
    "notes_sync",
    "stay_awake_pomodoro",
    "notch_controls",
    "agents_mirror"
  ]
}
```

### `hello_ack` (Host → Android)

```json
{
  "type": "hello_ack",
  "serverName": "LUIXIANG-PC",
  "version": "1.2.0",
  "protocolVersion": "1.2",
  "bindMode": "usb",
  "notchStyle": "pill",
  "enabledCapabilities": [
    "system_stats",
    "media_lyrics",
    "audio_mixer",
    "notes_sync",
    "stay_awake_pomodoro",
    "notch_controls",
    "agents_mirror"
  ]
}
```

- **Filtrado granular por capacidades:** DeskDeck habilita o oculta paneles específicos (por ejemplo, letras en vivo y selector de salida bajo `media_lyrics`, o tarjetas de agentes bajo `agents_mirror`) únicamente en función de `enabledCapabilities` devueltas por el host.
- **Keep-Alive y reconexión exponencial:** Ktor envía pings WebSocket cada **15 s**. Si la conexión cae (con `autoReconnect = true`), `DeskDeckClient` aplica backoff progresivo (`1,5 s → 3 s → 6 s → 12 s → 15 s`). Ante `HTTP 401`, la reconexión automática se detiene de inmediato.
- **Respaldo HTTP de telemetría:** `HostMonitorService` consume el stream `/ws` y cambia automáticamente a `GET /api/metrics` cada **1 s** si pasan > `3,5 s` sin fotogramas WebSocket.

---

## 3. Endpoints HTTP REST y WebSocket del Host (`rust-windows/src/bridge_server/mod.rs`)

Rutas reales expuestas por el servidor Axum en `:8765`:

| Método | Ruta | Capacidad / Uso | Propósito |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/health` | Base v1.2 | Comprobación de estado, versión y latencia (*Test Ping*) |
| `GET` | `/api/metrics` | `system_stats` | Respaldo HTTP de telemetría 1 s (mismo payload que el evento `system`) |
| `POST` | `/api/pair` | Wi-Fi LAN | Validación del `sessionId` efímero (60 s) del código QR |
| `POST` | `/api/shelf/push` | `notch_controls` | Respaldo HTTP (`DefaultBodyLimit(64 KiB)`, lectura `Bytes` tras auth) para enviar enlace o texto al Estante (*Shelf*) del Notch (`REST_FALLBACK_ENDPOINTS`). En Android, `ACTION_SEND` solo precarga el borrador en `ShelfQuickSendCard` (sin envío automático). |
| `GET` | `/ws` | Canal principal | WebSocket bidireccional JSON para saludo `hello`, eventos en vivo y todos los comandos de la Sección 4 |

> **Nota de implementación:** En `DeskDeckClient.kt`, solo `/api/shelf/push` posee respaldo REST; el resto de mutaciones (`action`, `media`, `obs`, `rule`, `audio`, `system_brightness`, `system_power`, `power_profile`, `process_kill`, `agent_reply`, `note_upsert`, `stay_awake_set`, `pomodoro_control`, `notch_control`, `phone_status`) operan únicamente sobre la sesión activa de WebSocket `/ws` o Bluetooth Classic RFCOMM.

---

## 4. Comandos Salientes (Android → Host)

Toda mutación incluye `type`, un `requestId` de 12 caracteres y `timestampMs`, y espera un `ack` correlacionado.

### Acuse Correlacionado `ack` (Host → Android)

```json
{
  "type": "ack",
  "requestId": "9f3c1e7b2a10",
  "commandType": "audio",
  "ok": true,
  "message": "Spotify: 72%",
  "timestampMs": 1765090000012
}
```

### Comandos del Ecosistema Notch y Productividad

**Respuesta a Agente IA (`agent_reply`):**
```json
{
  "type": "agent_reply",
  "requestId": "a7f2c901de44",
  "promptId": "prompt-42",
  "decision": "allow",
  "choiceLabel": null
}
```
Valores válidos para `decision`: `allow`, `always_allow`, `deny`, `choice`.

**Notas Sincronizadas (`note_upsert`):**
```json
{
  "type": "note_upsert",
  "requestId": "b19e84ac02f1",
  "noteId": "note-1",
  "title": "Lista de lanzamiento",
  "body": "Verificar rotación de pin TLS",
  "pinned": true,
  "deleted": false
}
```

**Stay Awake y Pomodoro (`stay_awake_set`, `pomodoro_control`):**
```json
{ "type": "stay_awake_set", "requestId": "c90a11ef34b2", "enabled": true, "durationMinutes": 60 }
```
```json
{ "type": "pomodoro_control", "requestId": "d44f02bc88e1", "command": "start", "durationMinutes": 25 }
```

**Controles del Notch, Estante y Estado del Teléfono (`notch_control`, `shelf_push`, `phone_status`):**
```json
{ "type": "notch_control", "requestId": "e12b77aa50c3", "action": "start_dictation", "viewId": null }
```
```json
{ "type": "shelf_push", "requestId": "f83d09cc12a4", "kind": "link", "title": "PR #42", "content": "https://github.com/..." }
```
```json
{ "type": "phone_status", "requestId": "19cd40ea71b8", "batteryPercent": 84, "isCharging": true }
```

### Comandos de Sistema, Audio, Medios y Macros

- **Mezclador de audio (`audio`):** `target` en `master | app | mic | output_device`, con `channelId`, `volume` (`0..100`), `isMuted` u `outputDevice`.
- **Reproducción multimedia (`media`):** `command` en `play_pause | next | previous | volume | seek | mute` y `value` entero opcional.
- **Macro (`action`):** `id`, `label`, `actionType` (`APP_LAUNCH`, `HOTKEY`, `SYSTEM`, `MEDIA`, `OBS`, `WEBHOOK`), `payload`.
- **Control de sistema:** `system_brightness` (`brightnessPercent: 10..100`), `system_power` (`lock | display_off | sleep | restart`), `power_profile` (`gaming | silent | performance`), `process_kill` (`pid`, `name`), `obs` (`onAir`), `rule` (`ruleId`, `active`).

> **Nota de transporte:** Las mutaciones anteriores viajan como mensajes JSON por `/ws` (USB / Wi-Fi TLS 1.3) o como líneas NDJSON por Bluetooth Classic RFCOMM; únicamente `/api/shelf/push` ofrece respaldo HTTP REST.

---

## 5. Eventos Entrantes (Host → Android por WS `/ws`)

| Evento `type` | Capacidad | Campos Principales |
| :--- | :--- | :--- |
| `system` / `telemetry` | `system_stats` | `cpuPercent`, `cpuTempC`, `cpuModel`, `gpuPercent`, `gpuTempC`, `gpuPowerW`, `gpuModel`, `ramUsedGb`, `ramTotalGb`, `vramUsedGb`, `vramTotalGb`, `netDownKbps`, `netUpKbps`, `pingMs`, `packetLossPercent`, `uptime`, `disks[]`, `processes[]`, `batteryPercent`, `batteryCharging`, `powerProfile` |
| `media` | `media_lyrics` | `source`, `title`, `artist`, `albumArtUrl`, `positionSec`, `durationSec`, `isPlaying`, `volume`, `isMuted`, `lyrics[]`, `activeLyricIndex`, `outputDevice`, `availableOutputDevices[]` |
| `audio` / `audioMixer` | `audio_mixer` | `micVolume`, `isMicMuted`, `channels[]` (`id`, `appName`, `iconKey`, `volume`, `isMuted`) |
| `brightness` / `system_brightness` | `notch_controls` | `brightnessPercent` |
| `power_profile` / `system_power_profile` | `notch_controls` | `profile` (`gaming`, `silent`, `performance`) |
| `obs` | `notch_controls` | `onAir`, `subtitle` |
| `devops` | Base v1.2 | `buildStatus`, `buildBranch`, `deployStatus`, `deployEnv`, `roomTempC`, `progressPercent` |
| `notify` / `notification` | Base v1.2 | `title`, `body`, `accent` |
| `agent_prompt` | `agents_mirror` | `promptId`, `clientName`, `title`, `detail`, `commandPreview`, `kind`, `signerVerified`, `isScriptRunner`, `choices[]`, `remainingSec` |
| `agent_prompt_resolved` | `agents_mirror` | `promptId`, `resolution` (`allowed`, `always_allowed`, `choice_selected`, `denied`, `expired`, `locked_out`) — cierra automáticamente la tarjeta en Android |
| `notes_sync` | `notes_sync` | `notes[]` (`noteId`, `title`, `body`, `pinned`, `updatedAtMs`) |
| `stay_awake` / `stay_awake_state` | `stay_awake_pomodoro` | `enabled`, `durationMinutes`, `remainingSeconds` |
| `pomodoro` / `pomodoro_state` | `stay_awake_pomodoro` | `modeLabel`, `isRunning`, `remainingSeconds`, `totalSeconds` |
| `ack` | Base v1.2 | `requestId`, `commandType`, `ok`, `message`, `timestampMs` |
