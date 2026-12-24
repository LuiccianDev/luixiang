# DeskDeck Bridge Contract (Protocol v1.2)

> **Home:** [DeskDeck README](../README.md) · **Windows Connection & Firewall:** [Connection Guide](../../docs/ANDROID_CONNECTION_GUIDE.md) · **Architecture:** [Architecture & Performance](ARCHITECTURE.md)

This specification defines the exact communication contract between **DeskDeck Android** (`app-android/`, Kotlin + Jetpack Compose + Material 3 + Ktor) and **Luixiang Desktop Notch Studio (`../../rust-windows`, protocol v1.2)**, as well as any local server compatible with v1.2.

---

## 1. Transport, Security, and Privacy

| Parameter | USB Mode (`USB_ADB` — Recommended) | Wi-Fi LAN Mode (`WIFI_LAN` — Opt-In) | Bluetooth Mode (`BLUETOOTH_RFCOMM` — SPP) |
| :--- | :--- | :--- | :--- |
| **Hosts / Identifier** | `127.0.0.1`, `localhost` (`adb reverse`) | RFC 1918 private (`10.*`, `172.16–31.*`, `192.168.*`), `169.254.*`, or `*.local` | Paired Bluetooth MAC (`AA:BB:CC:DD:EE:FF`) + UUID `94f39d29-7d6d-437d-973b-fba39e49d4ee` |
| **Port / Service** | `8765` (`adb reverse tcp:8765 tcp:8765`) | `8765` (mDNS `_luixiang._tcp.local`) | SDP `"Luixiang DeskDeck Bridge v1.2"` (`AF_BTH` / `BTHPROTO_RFCOMM`) |
| **Live Channel** | `ws://127.0.0.1:8765/ws` | **TLS 1.3 required:** `wss://<host>:8765/ws` (`max_message_size = 512 KiB`, `max_frame_size = 128 KiB`) | `\n`-delimited NDJSON (max **`512 KiB`/line** in `readBoundedLine`) |
| **REST Base URL** | `http://127.0.0.1:8765/api/*` | **TLS 1.3 required:** `https://<host>:8765/api/*` | Not applicable (all traffic flows over the RFCOMM stream) |
| **Authentication** | `Authorization: Bearer <token>` | `Authorization: Bearer <token>` + **Certificate `SHA-256` pin** | First frame `{"type":"auth","token":"..."}` → `auth_ack` (`5 s` timeout) |
| **Android Storage** | Android Keystore `AES-256-GCM` (`SecureTokenVault`) | Android Keystore `AES-256-GCM` (`SecureTokenVault`) | Android Keystore `AES-256-GCM` (`SecureTokenVault`) |

### Bluetooth Classic RFCOMM (SPP) Handshake

Implemented symmetrically in `BluetoothRfcommConnector.kt` and `../../rust-windows/src/bridge_server/bt_rfcomm.rs`:

1. **Client → Host (first NDJSON frame, `5 s` limit):**
   ```json
   { "type": "auth", "token": "<bearer_token>" }
   ```
2. **Host → Client (constant-time check against DPAPI vault):**
   ```json
   { "type": "auth_ack", "ok": true, "protocolVersion": "1.2", "bindMode": "bluetooth_rfcomm", "timestampMs": 1765090000000 }
   ```
   On failure, returns `ok: false` with `error` set to `INVALID_AUTH_JSON | UNAUTHORIZED` (or closes after `BT_AUTH_TIMEOUT`).
3. **v1.2 Greeting and Heartbeat:** After a successful `auth_ack`, `DeskDeckClient` sends `hello` and maintains a `{"type":"ping"}` ↔ `{"type":"pong"}` heartbeat every `15 s`. The host accepts up to `4` concurrent RFCOMM clients.

### Mandatory Client and Host Rules

1. **No `Origin` header:** Android Ktor/OkHttp requests (in both `DeskDeckClient` and `HostMonitorService`) never send `Origin` (`BrowserOriginBlocked`), preventing CSWSH attacks.
2. **No credentials in URLs:** Tokens never travel in query parameters (`?token=...` → `QueryTokenForbidden`). Authentication uses `Authorization: Bearer <token>` exclusively.
3. **Strict TLS Pinning on Wi-Fi LAN:** Unencrypted LAN traffic or missing/invalid 64-hex-character `SHA-256` fingerprints are blocked by `BridgeEndpointValidator` and `BridgeOkHttpFactory` (no redirects, network interceptor, local-only `Dns` filter, and `leaf.checkValidity()` check). `WifiLanWss` pairing atomically requires and consumes a single-use ephemeral QR session (`60 s`), capped at `16` paired devices. In `BLUETOOTH_RFCOMM` mode all HTTP/REST fallback is blocked, and `DeskDeckClient` preview mode disables REST (`allowRestWhenPreview = false`).
4. **Payload-free audit, artwork, and safe clipboard:** Sensitive entries flagged by password managers are never forwarded to Android, and host logs store metadata only (`0` payload bytes). `ArtworkModelResolver.kt` accepts only `data:image/(png|jpeg|jpg|webp);base64,...` URIs up to `256 KiB` decoded (rejecting `https://`, `http://`, `file://`, and `content://`), aligned with the host cover cap (`192 KiB` / `~256 KiB` Base64). The `10.0.2.2` emulator exception is scoped strictly to `src/debug/res/xml/network_security_config.xml`.

### Ephemeral QR Code Schema (60 seconds · Wi-Fi LAN)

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
> The QR code **never** carries the Bearer token in plaintext; it only contains the local address, port, ephemeral session ID, vault slot, and TLS `SHA-256` fingerprint.

---

## 2. Initial Greeting (`hello` / `hello_ack`), Capabilities, and Reconnection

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

- **Granular capability filtering:** DeskDeck enables or hides specific panels (for example, live lyrics and output picker under `media_lyrics`, or agent cards under `agents_mirror`) strictly according to `enabledCapabilities` returned by the host.
- **Keep-Alive and exponential backoff:** Ktor sends WebSocket pings every **15 s**. If the connection drops (with `autoReconnect = true`), `DeskDeckClient` applies progressive backoff (`1.5 s → 3 s → 6 s → 12 s → 15 s`). On `HTTP 401`, automatic reconnection halts immediately.
- **HTTP telemetry fallback:** `HostMonitorService` consumes the `/ws` stream and automatically switches to `GET /api/metrics` every **1 s** if more than `3.5 s` elapse without WebSocket frames.

---

## 3. Host HTTP REST and WebSocket Endpoints (`rust-windows/src/bridge_server/mod.rs`)

Actual routes exposed by the Axum server on `:8765`:

| Method | Path | Capability / Usage | Purpose |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/health` | Base v1.2 | Health, version, and latency check (*Test Ping*) |
| `GET` | `/api/metrics` | `system_stats` | 1 s HTTP telemetry fallback (same payload as the `system` event) |
| `POST` | `/api/pair` | Wi-Fi LAN | Validation of the ephemeral (60 s) QR code `sessionId` |
| `POST` | `/api/shelf/push` | `notch_controls` | HTTP fallback (`DefaultBodyLimit(64 KiB)`, `Bytes` read after auth) to send a link or text to the Notch *Shelf* (`REST_FALLBACK_ENDPOINTS`). On Android, `ACTION_SEND` only pre-fills the draft in `ShelfQuickSendCard` (no auto-send). |
| `GET` | `/ws` | Primary channel | Bidirectional JSON WebSocket for the `hello` handshake, live events, and all commands in Section 4 |

> **Implementation note:** In `DeskDeckClient.kt`, only `/api/shelf/push` has a REST fallback; all other mutations (`action`, `media`, `obs`, `rule`, `audio`, `system_brightness`, `system_power`, `power_profile`, `process_kill`, `agent_reply`, `note_upsert`, `stay_awake_set`, `pomodoro_control`, `notch_control`, `phone_status`) run exclusively over the active WebSocket `/ws` or Bluetooth Classic RFCOMM session.

---

## 4. Outbound Commands (Android → Host)

Every mutation includes `type`, a 12-character `requestId`, and `timestampMs`, and expects a correlated `ack`.

### Correlated Receipt `ack` (Host → Android)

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

### Notch Ecosystem and Productivity Commands

**AI Agent Reply (`agent_reply`):**
```json
{
  "type": "agent_reply",
  "requestId": "a7f2c901de44",
  "promptId": "prompt-42",
  "decision": "allow",
  "choiceLabel": null
}
```
Valid values for `decision`: `allow`, `always_allow`, `deny`, `choice`.

**Synchronized Notes (`note_upsert`):**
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

**Stay Awake and Pomodoro (`stay_awake_set`, `pomodoro_control`):**
```json
{ "type": "stay_awake_set", "requestId": "c90a11ef34b2", "enabled": true, "durationMinutes": 60 }
```
```json
{ "type": "pomodoro_control", "requestId": "d44f02bc88e1", "command": "start", "durationMinutes": 25 }
```

**Notch Controls, Shelf, and Phone Status (`notch_control`, `shelf_push`, `phone_status`):**
```json
{ "type": "notch_control", "requestId": "e12b77aa50c3", "action": "start_dictation", "viewId": null }
```
```json
{ "type": "shelf_push", "requestId": "f83d09cc12a4", "kind": "link", "title": "PR #42", "content": "https://github.com/..." }
```
```json
{ "type": "phone_status", "requestId": "19cd40ea71b8", "batteryPercent": 84, "isCharging": true }
```

### System, Audio, Media, and Macro Commands

- **Audio mixer (`audio`):** `target` in `master | app | mic | output_device`, with `channelId`, `volume` (`0..100`), `isMuted`, or `outputDevice`.
- **Media playback (`media`):** `command` in `play_pause | next | previous | volume | seek | mute` and optional integer `value`.
- **Macro (`action`):** `id`, `label`, `actionType` (`APP_LAUNCH`, `HOTKEY`, `SYSTEM`, `MEDIA`, `OBS`, `WEBHOOK`), `payload`.
- **System control:** `system_brightness` (`brightnessPercent: 10..100`), `system_power` (`lock | display_off | sleep | restart`), `power_profile` (`gaming | silent | performance`), `process_kill` (`pid`, `name`), `obs` (`onAir`), `rule` (`ruleId`, `active`).

> **Transport note:** The mutations above travel as JSON messages over `/ws` (USB / Wi-Fi TLS 1.3) or as NDJSON lines over Bluetooth Classic RFCOMM; only `/api/shelf/push` provides an HTTP REST fallback.

---

## 5. Inbound Events (Host → Android over WS `/ws`)

| Event `type` | Capability | Key Fields |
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
| `agent_prompt_resolved` | `agents_mirror` | `promptId`, `resolution` (`allowed`, `always_allowed`, `choice_selected`, `denied`, `expired`, `locked_out`) — automatically dismisses the card on Android |
| `notes_sync` | `notes_sync` | `notes[]` (`noteId`, `title`, `body`, `pinned`, `updatedAtMs`) |
| `stay_awake` / `stay_awake_state` | `stay_awake_pomodoro` | `enabled`, `durationMinutes`, `remainingSeconds` |
| `pomodoro` / `pomodoro_state` | `stay_awake_pomodoro` | `modeLabel`, `isRunning`, `remainingSeconds`, `totalSeconds` |
| `ack` | Base v1.2 | `requestId`, `commandType`, `ok`, `message`, `timestampMs` |
