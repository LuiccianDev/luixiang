# PERSISTENCE_AND_STORAGE.md — Esquemas de Persistencia Local, SQLite y Exclusiones

Especificación exacta de dónde vive cada dato en **Windows 10/11**, cómo se serializa de forma segura, qué reglas de respaldo `.bak` aplican al editar archivos externos y qué datos tienen **prohibición absoluta** de guardarse en texto plano.

---

## 1. Mapa de Almacenamiento en Windows

| Almacén | Ubicación exacta en Windows | Contenido permitido | Cifrado / Protección |
| :--- | :--- | :--- | :--- |
| **Configuración del usuario** | `%APPDATA%\Luixiang\config.json` | Preferencias visuales, atajos, configuración opt-in de Android Bridge, los 13 permisos MCP y metadatos de dispositivos vinculados (sin secretos). | Escritura atómica (`config.json.tmp` → rename) + ACL de usuario Windows. |
| **Base de datos local** | `%LOCALAPPDATA%\Luixiang\luixiang.db` (SQLite · WAL mode) | Notas rápidas, tareas (`Todo`), ítems de Bandeja (`Shelf`), historial filtrado del portapapeles y anillo de auditoría sin payloads. | Permisos NTFS del usuario actual + WAL (`PRAGMA journal_mode = WAL`). |
| **Certificado TLS LAN** | `%LOCALAPPDATA%\Luixiang\certs\lan-bridge.pem` | Certificado autofirmado para Wi-Fi LAN (`wss://`) + huella `SHA-256`. | Clave privada protegida con DPAPI (`lan-bridge.key.dpapi`). |
| **Bóveda de Secretos** | Windows Credential Manager (`CRED_TYPE_GENERIC`) | `luixiang/gemini_api` y `luixiang/deskdeck_bridge_token`. | **Windows DPAPI** (`CryptProtectData`) + **Windows Hello** opt-in. |
| **Respaldos MCP** | Junto al archivo original del cliente (`*.bak`) | Copia intacta previa a cualquier inyección del botón `Connect`. | Conserva permisos originales del archivo del cliente. |

---

## 2. Esquema Canónico de `%APPDATA%\Luixiang\config.json`

Incluye siempre `schemaVersion` para migraciones limpias entre versiones sin perder preferencias:

```json
{
  "schemaVersion": 2,
  "language": null,
  "shell": {
    "style": "notch",
    "theme": "oled",
    "scaleTier": 100,
    "sideNotchEdge": "right",
    "sideNotchEnabled": true,
    "sideDictationScale": 100,
    "highFrequencyMode": false,
    "musicBeatSync": true,
    "hiddenCarouselModules": ["camera"],
    "displayIndex": -1,
    "autoOpenOnAlert": true
  },
  "shortcuts": {
    "camera_voice": "Ctrl+K",
    "open_camera": "Alt+F",
    "toggle_expand": "Alt+N",
    "play_pause": "Alt+P",
    "start_dictation": "Alt+D",
    "toggle_clipboard": "Ctrl+Shift+V"
  },
  "vaultPolicy": {
    "requireWindowsHello": true,
    "askAiProfile": "fast"
  },
  "androidBridge": {
    "enabled": false,
    "autoStartWithNotch": false,
    "transport": "usb_adb",
    "port": 8765,
    "requireNotchConfirmForPowerAndKill": true,
    "capabilities": {
      "system_stats": true,
      "media_lyrics": true,
      "audio_mixer": true,
      "notes_sync": true,
      "stay_awake_pomodoro": true,
      "notch_controls": true,
      "agents_mirror": true
    },
    "pairedDevices": []
  },
  "mcpServer": {
    "enabled": false,
    "autoLaunchHelper": true,
    "requireApprovalOnSensitive": true,
    "mirrorApprovalsToAndroid": true,
    "autoDenyOnSessionLock": true,
    "approvalTimeoutSec": 120,
    "permissions": {
      "read_clipboard": false,
      "read_files_shelf": false,
      "read_calendar_todo_notes": false,
      "control_timers_awake": false,
      "show_notch_alerts": false,
      "control_media_audio": false,
      "change_notch_settings": false,
      "manage_plugins": false,
      "capture_ocr": false,
      "dev_ports_telemetry": false,
      "run_quick_actions": false,
      "create_items": false,
      "delete_clear_items": false
    },
    "connectedClients": {
      "claude_desktop": false,
      "claude_code": false,
      "cursor": false,
      "codex": false,
      "antigravity": false
    }
  },
  "ringConfig": {
    "ringCount": 2,
    "holdToRun": true
  },
  "audioInputDsp": {
    "echoCancellation": true,
    "noiseSuppression": true,
    "autoGainControl": true
  },
  "faceIdHelloConfig": {
    "protectClipboard": true,
    "confirmCriticalActions": true,
    "autoLockMinutes": 5
  }
}
```

> **Invariante al cargar `config.json`:** Al arrancar y al guardar, Rust invoca `enforce_invariants()` para validar `language` (`'en'` | `'es'` sanitizado), asegurar que `delete_clear_items` nunca quede activo sin permiso de lectura y normalizar `autoLockMinutes` (`0 | 2 | 5 | 15`) y `askAiProfile` (`'fast' | 'balanced'`). Los campos legados `ringConfig` y `shortcuts.open_ring` permanecen aceptados en deserialización por retrocompatibilidad aunque la UI de Action Ring fue retirada.

---

## 3. Esquema SQLite (`%LOCALAPPDATA%\Luixiang\luixiang.db`)

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS notes (
  note_id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  pinned INTEGER NOT NULL DEFAULT 0,
  updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS todos (
  todo_id TEXT PRIMARY KEY,
  text TEXT NOT NULL,
  done INTEGER NOT NULL DEFAULT 0,
  created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS shelf_items (
  item_id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,            -- 'file' | 'link' | 'text'
  title TEXT NOT NULL,
  ref_value TEXT NOT NULL,       -- ruta local o URL
  added_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS clipboard_history (
  entry_id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,            -- 'text' | 'link' | 'hex' | 'code' | 'image_ref'
  preview TEXT NOT NULL,
  pinned INTEGER NOT NULL DEFAULT 0,
  captured_at_ms INTEGER NOT NULL
);

-- Auditoría estrictamente SIN payloads (0 bytes de argumentos ni respuestas)
CREATE TABLE IF NOT EXISTS connection_audit (
  id TEXT PRIMARY KEY,
  timestamp_utc_ms INTEGER NOT NULL,
  channel TEXT NOT NULL CHECK (channel IN ('mcp', 'android')),
  client_id TEXT NOT NULL,
  action_name TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK (outcome IN ('ok', 'denied', 'expired', 'blocked'))
);

CREATE TABLE IF NOT EXISTS notifications (
  id TEXT PRIMARY KEY,
  source TEXT NOT NULL,
  title TEXT NOT NULL,
  message TEXT NOT NULL,
  level TEXT NOT NULL,
  copy_text TEXT,
  open_target TEXT,
  created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS hydration_daily (
  date_key TEXT PRIMARY KEY,
  total_ml INTEGER NOT NULL DEFAULT 0,
  goal_ml INTEGER NOT NULL DEFAULT 1500,
  hourly_json TEXT NOT NULL DEFAULT '[]',
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_time ON connection_audit(timestamp_utc_ms DESC);
```

### Política de Retención y Límites
- **`connection_audit`:** Máximo `500` registros más recientes (rotación FIFO automática al insertar) y botón **Limpiar** desde UI (`audit_clear`).
- **`clipboard_history`:** Máximo `100` entradas no fijadas. Antes de insertar, **siempre** comprobar `is_clipboard_concealed(...)` y descartar cualquier ítem de gestores de contraseñas sin tocar disco.
- **`notifications`:** Máximo `50` alertas recientes en cola.
- **`hydration_daily`:** Mantiene registro diario local (`YYYY-MM-DD`, objetivo base `1500 ml`) con poda automática de entradas mayores a **90 días**.

Para reglas completas de seguridad y cifrado, consulta [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md).

---

## 4. Política de Respaldo `.bak` para Clientes MCP Externos

Cuando el usuario hace clic en **Connect** en **MCP y Agentes**, `rust-windows` debe seguir este algoritmo atómico:

1. Localizar el archivo destino (`claude_desktop_config.json`, `mcp.json`, `config.toml` o `mcp_config.json`).
2. Si existe, copiarlo íntegramente a `<ruta>.bak` (o `<ruta>.<timestamp>.bak` si ya existe un `.bak`) **antes** de modificarlo.
3. Parsear el JSON/TOML existente preservando todas las demás claves y servidores MCP del usuario.
4. Inyectar o actualizar únicamente el bloque `luixiang` (con `startup_timeout_sec = 30` y `tool_timeout_sec = 180` en Codex).
5. Escribir a `<ruta>.tmp` y renombrar atómicamente sobre `<ruta>`.
6. Al desconectar (`connect: false`), eliminar solo la entrada `luixiang` sin alterar el resto del archivo.

---

## 5. Lista Roja — Datos Prohibidos en Texto Plano o `localStorage`

- [ ] **Nunca** persistir `GEMINI_API_KEY` ni el Bearer token de DeskDeck en `config.json`, SQLite, logs ni `localStorage`.
- [ ] **Nunca** guardar argumentos ni respuestas de llamadas MCP en `connection_audit` ni en archivos de log.
- [ ] **Nunca** almacenar ítems del portapapeles con formatos `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` u `org.nspasteboard.ConcealedType`.
- [ ] **Nunca** incluir el Bearer token dentro del JSON del código QR efímero de 60 s.
