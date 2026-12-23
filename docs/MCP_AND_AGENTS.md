# MCP_AND_AGENTS.md — Servidor MCP 100 % Local, 13 Permisos y Tarjetas de Agentes

Especificación completa del servidor **Model Context Protocol (MCP)** local de **Luixiang Desktop Notch Studio**, su catálogo de permisos granulares, los 5 clientes soportados y el flujo interactivo de aprobación en el Notch y DeskDeck Android.

---

## 1. Arquitectura de Transporte Local (Cero Puertos de Red)

```text
Cliente IA (Claude Code / Codex / Cursor / Claude Desktop / Antigravity)
   │  JSON-RPC 2.0 sobre stdio (stdin / stdout)
   ▼
luixiang-mcp.exe  (helper ligero, timeouts recomendados: 30 s arranque / 180 s tool)
   │  Windows Named Pipe privado con DACL por usuario:
   │  \\.\pipe\luixiang-mcp-<USER_SID>
   ▼
luixiang.exe      (evalúa 13 permisos → puerta Notch 120 s → ejecuta → auditoría 0 B)
```

- **Apagado por defecto (`enabled: false`):** no se crea el Named Pipe hasta que el usuario enciende **Activar servidor MCP local** en **Configuración › Conexiones › MCP y Agentes**.
- **Concurrencia acotada y cancelación por sesión:** el servidor Named Pipe (`pipe_transport.rs`) limita conexiones concurrentes mediante `Semaphore(16)` y propaga cancelación inmediata por sesión (`disconnect_tx`/`disconnect_rx`).
- **Descubrimiento dinámico (`tools/list`):** solo las herramientas cuyos interruptores están activos aparecen ante la IA. Cada cambio de interruptor emite `notifications/tools/list_changed` sin requerir reinicio del cliente. Al desactivar un permiso se limpia además la caché `AlwaysAllow` (`clear_always_allowed()`).

---

## 2. Catálogo Completo: 13 Permisos Granulares (4 Categorías · 28 Herramientas)

Todos los interruptores comienzan desactivados (`OFF`) por mínimo privilegio.

### Categoría 1 — Lectura e Inspección (4 permisos)
| ID del permiso | Título en UI | Herramientas MCP expuestas | Puerta Notch 120 s |
| :--- | :--- | :--- | :--- |
| `read_clipboard` | Leer historial del portapapeles | `clipboard_search`, `clipboard_recent` | No (excluye contraseñas; exige `HelloUnlockLease` y sesión desbloqueada) |
| `read_files_shelf` | Leer archivos en Bandeja (Shelf) | `shelf_list`, `shelf_inspect` | **Sí** |
| `read_calendar_todo_notes` | Leer agenda, tareas y notas | `agenda_list`, `todo_list`, `notes_read` | No |
| `dev_ports_telemetry` | Consultar telemetría del sistema | `telemetry_snapshot`, `ai_quotas_read` | No |

### Categoría 2 — Control del Entorno (4 permisos)
| ID del permiso | Título en UI | Herramientas MCP expuestas | Puerta Notch 120 s |
| :--- | :--- | :--- | :--- |
| `control_timers_awake` | Controlar Pomodoro, hidratación y Stay Awake | `pomodoro_control`, `stay_awake_set`, `water_log` | No |
| `show_notch_alerts` | Mostrar alertas en el Notch | `notch_notify`, `notch_status_banner` | No |
| `control_media_audio` | Controlar multimedia y mezclador WASAPI | `media_control`, `audio_mixer_set` | No |
| `change_notch_settings` | Leer y ajustar preferencias del Notch | `settings_get`, `settings_patch` | No (sin acceso a bóveda) |

### Categoría 3 — Automatización y Captura (3 permisos)
| ID del permiso | Título en UI | Herramientas MCP expuestas | Puerta Notch 120 s |
| :--- | :--- | :--- | :--- |
| `manage_plugins` | Explorar y gestionar complementos | `plugins_list`, `plugins_toggle` | **Sí** |
| `capture_ocr` | Capturar pantalla y extraer texto (OCR) | `screen_capture_ocr` | **Sí** |
| `run_quick_actions` | Ejecutar acciones rápidas del Notch | `quick_action_run`, `ring_preset_trigger` *(legado)* | **Sí** |

### Categoría 4 — Escritura y Acciones Críticas (2 permisos)
| ID del permiso | Título en UI | Herramientas MCP expuestas | Regla especial |
| :--- | :--- | :--- | :--- |
| `create_items` | Crear notas, tareas y añadir a File Tray | `todo_create`, `notes_upsert`, `shelf_add` | No destructiva |
| `delete_clear_items` | Borrar ítems o limpiar File Tray | `items_delete`, `shelf_clear` | **Sí (siempre)** + exige al menos 1 permiso de **Lectura** activo |

---

## 3. Presets Rápidos Disponibles en UI

| Preset | Permisos activados | Uso recomendado |
| :--- | :--- | :--- |
| **Solo lectura** (`read_only`) | Los 4 permisos de *Lectura e Inspección* (`read_clipboard`, `read_files_shelf`, `read_calendar_todo_notes`, `dev_ports_telemetry`) | Consultar contexto del escritorio sin permitir cambios. |
| **Productividad** (`productivity`) | Los 4 de *Lectura* + `control_timers_awake`, `show_notch_alerts`, `control_media_audio` y `create_items` (8 permisos) | Flujo diario asistido con alertas, Pomodoro, notas y lectura segura. |
| **Revocar todo** (`revoke_all`) | 0 permisos activos (`0` herramientas visibles) | Cierre inmediato de superficie MCP. |

---

## 4. Clientes Compatibles y Conexión Rápida (`Connect`)

La sección **Conexión rápida de clientes (Connect)** genera la configuración exacta con respaldo `.bak` automático y timeouts recomendados (`startup_timeout_sec = 30`, `tool_timeout_sec = 180`):

| Cliente | Ruta / Comando de registro en Windows | Soporte Hooks |
| :--- | :--- | :--- |
| **Claude Desktop** | `%APPDATA%\Claude\claude_desktop_config.json` | No |
| **Claude Code** | `%USERPROFILE%\.claude.json` (CLI: `claude mcp add --scope user luixiang -- "<ruta>\luixiang-mcp.exe" --stdio`) | **Sí** |
| **Cursor** | `%USERPROFILE%\.cursor\mcp.json` | **Sí** |
| **Codex** | `%USERPROFILE%\.codex\config.toml` (`startup_timeout_sec = 30`, `tool_timeout_sec = 180`) | **Sí** |
| **Antigravity** | `%USERPROFILE%\.gemini\antigravity\mcp_config.json` | **Sí** |

---

## 5. Tarjetas Interactivas del Notch y Espejo Android (`AgentApprovalCard.tsx`)

Cuando un agente solicita una acción sensible o plantea una pregunta de opción múltiple:

1. **Modo Permiso (`kind: "permission"`):** muestra cliente, estado de firma Authenticode (o aviso ámbar si el padre es un *script runner* — detecta intérpretes como `node`, `python3.*`, `java`, `sh`, `zsh`, `pwsh`, `powershell_ise`, `ruby`, `perl`, `php`, `uvx`, `npx`, `wt`, `conhost`, etc.), vista previa del comando, cuenta regresiva tabular de **120 s** y acciones **Deny** / **Allow** / **Always allow**. Tras completarse la espera de aprobación, el runtime re-verifica que el permiso siga activo antes de ejecutar la herramienta.
2. **Modo Decisión Múltiple (`kind: "choice"`):** muestra botones de selección directa (estilo Codex) que devuelven `choiceLabel` al agente.
3. **Espejo en DeskDeck Android:** si **Espejar aprobaciones en DeskDeck Android** y **Android Bridge** están activos, la tarjeta aparece en ambos dispositivos. Responder en cualquiera de los dos cierra automáticamente el otro mediante `agent_prompt_resolved`.
4. **Bloqueo automático:** al detectar `WTS_SESSION_LOCK`, toda solicitud pendiente pasa a `locked_out` y se registra en la tabla **Actividad (Auditoría sin payloads)** filtrable por canal (`Todos`, `MCP`, `Android`) y por resultado (`Permitido`, `Denegado`, `Expirado`, `Bloqueado`).
5. **Validaciones en herramientas de UI y ajustes:** `notch_notify` rechaza esquemas no permitidos distintos a rutas de unidad (`has_explicit_non_drive_scheme`), y `settings_patch` valida listas cerradas para `shell.style`, `theme` y `side_notch_edge`.
