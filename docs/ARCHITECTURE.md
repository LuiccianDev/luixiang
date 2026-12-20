# ARCHITECTURE.md — Arquitectura Técnica de Luixiang Desktop Notch Studio

Visión arquitectónica del monorepo **Luixiang** (**v0.1.0**): cómo interactúan la capa web React/TypeScript (`src/` + Vite 8 en `vite.config.ts`), el host nativo Tauri v2 + Win32 en Rust ([`../rust-windows/`](../rust-windows/README.md)), el servidor MCP local (`luixiang-mcp.exe`) y el cliente Android integrado ([`../app-android/`](../app-android/README.md)).

---

## 1. Diagrama General del Ecosistema

```text
┌────────────────────────────────────────────────────────────────────────────┐
│                       LUIXIANG DESKTOP NOTCH STUDIO                        │
│                                                                            │
│  ┌────────────────────────────────────┐   ┌─────────────────────────────┐  │
│  │ CAPA WEB / WEBVIEW (React 19 + TW4)│   │ DEV SERVER (vite.config.ts) │  │
│  │  • src/config/  (tipos y catálogos)│◄─►│  • Vite 8 HMR puro          │  │
│  │  • src/engine/  (motores + IPC)    │   │  • http://127.0.0.1:3000    │  │
│  │  • src/components/ (UI + WebGL)    │   │  • beforeDevCommand Tauri   │  │
│  └────────────────┬───────────────────┘   └─────────────────────────────┘  │
│                   │ IPC Tauri v2 (nativeIpc.ts ↔ ipc.rs, cero secretos)    │
│  ┌────────────────▼─────────────────────────────────────────────────────┐  │
│  │ RUNTIME NATIVO WINDOWS (rust-windows · Tauri v2 + Win32 + DPAPI)     │
│  │  • main.rs / desktop_window.rs (WS_EX_NOACTIVATE + click-through)    │
│  │  • storage.rs (config.json atómico + SQLite WAL luixiang.db)         │
│  │  • vault.rs (Windows Credential Manager + DPAPI + Windows Hello)     │
│  │  • hardware_audio.rs / media_service.rs / lyrics_client.rs           │
│  │  • ai_service.rs (Gemini Dictado SMART y Ask AI desde Rust)          │
│  │  • command_bus.rs (Puerta Notch 120 s + WTS_SESSION_LOCK + Audit 0B) │  │
│  └───────────────┬───────────────────────────────────┬──────────────────┘  │
└──────────────────┼───────────────────────────────────┼─────────────────────┘
                   │                                   │
   Opt-in: USB 127.0.0.1:8765             Opt-in: stdio + Named Pipe DACL
   Wi-Fi LAN TLS 1.3 | BT RFCOMM SPP      \\.\pipe\luixiang-mcp-<USER_SID>
                   │                                   │
┌──────────────────▼──────────────────┐ ┌──────────────▼─────────────────────┐
│   DESKDECK ANDROID (app-android/)   │ │      CLIENTES MCP LOCALES          │
│  Kotlin 2.4 + Compose + Ktor 3.1    │ │  Claude Desktop · Claude Code      │
│  Protocolo v1.2 (8 páginas 1:1)     │ │  Cursor · Codex · Antigravity      │
└─────────────────────────────────────┘ └────────────────────────────────────┘
```

---

## 2. Separación en 3 Capas Web + Runtime Nativo

### Capa 1 — Contratos y Catálogos (`src/config/`)
- **`types.ts`:** Tipos de dominio globales (carcasa, vistas del carrusel, tracks, notificaciones, plugins, configuración de dictado, audio, ojos y atajos).
- **`data.ts`:** Datos iniciales, catálogos de módulos, presets de auroras y configuración por defecto segura (servicios opt-in apagados por defecto, ventana de Configuración cerrada al iniciar).

### Capa 2 — Motores Puros, i18n, Adaptador IPC y Pruebas (`src/engine/`, `src/i18n/`, `src/app/`)
Toda lógica matemática, de estado puro, localización, comunicación IPC o validación de seguridad reside fuera de React y cuenta con **56 pruebas unitarias** ejecutables en Node con `npm run test` (`tsx --test`):

| Dominio | Módulos en `src/engine/`, `src/i18n/` y `src/app/` | Responsabilidad principal |
| :--- | :--- | :--- |
| **Internacionalización EN/ES** | `src/i18n/` (`en.ts`, `es.ts`, `index.ts`, `I18nContext.tsx`, `types.ts`) | Diccionarios tipados con paridad 1:1 de claves y placeholders `{var}`, autodetección de idioma en primer arranque, localización de errores IPC (`err.ipc.*`) y sincronización en vivo con `settingsBridge.ts`. |
| **Adaptador IPC Nativo** | `nativeIpc.ts`, `settingsBridge.ts` | Puente tipado hacia `window.__TAURI__`, degradación limpia en navegador web, snapshot/acciones optimistas de Configuración (`language`, sliders) y cálculo diferencial de rectángulos interactivos para click-through. |
| **Cámara WYSIWYG** | `cameraFrame.ts`, `devices.ts` | Recorte centrado exacto (`1:1`, `4:3`, `16:9`), detección de barras negras simétricas del driver (`detectSymmetricBlackBars`) y verificación fail-closed de Windows Hello. |
| **Conexiones, Android Bridge, QR y MCP** | `connections.ts`, `qrCode.ts`, `connections.test.ts` | Contratos DeskDeck v1.1/v1.2, codificador QR ISO/IEC 18004 efímero de 60 s, validación anti-CSWSH/LAN-TLS, 13 permisos MCP en 4 categorías, presets, puerta de aprobación 120 s y filtros de auditoría sin payloads. |
| **Dictado IA SMART y Acústica** | `dictation.ts`, `dictationClient.ts` | Push-to-Talk en modo SMART bilingüe ES/EN (ejecutado exclusivamente en Rust vía `ai_service.rs` + DPAPI), calibración ambiental explícita de 2 s sobre `Float32Array` 32-bit, clasificación de 4 entornos y deshacer atómico. |
| **Motor Óptico 60 FPS** | `fluid.ts`, `glow.ts`, `rim.ts`, `rhythm.ts`, `telemetry.ts`, `ambient.ts`, `color.ts` | WebGL FBO a 1/4 de resolución (3 planos/px, sin `pow()`), sincronización BPM, brillo interior dinámico, hibernación diferida y certificación de 60 FPS sin asignaciones por frame. |
| **Geometría, Física y Ojos** | `spring.ts`, `scale.ts`, `stage.ts`, `perimeter.ts`, `eyes.ts`, `wallpaper.ts` | Física spring amortiguada persistible, escalas globales (`100%`–`120%`), escala de dictado lateral (`80%`/`90%`/`100%`), orejas cóncavas SVG, 5 gestos expresivos y contraste adaptativo sobre fondo HD. |
| **Hardware, Atajos y SFX** | `shortcuts.ts`, `sfx.ts`, `plugins.ts`, `engine.test.ts` | Grabador de 6 atajos globales sin colisiones (sin `open_ring`), síntesis Glass Marimba con mapeo por categoría y utilidades de formato. |

### Capa 3 — Interfaz Modular React (`src/components/` y `src/hooks/`)
- **Escenario Principal (`src/App.tsx` + `src/hooks/`):** Orquesta el estado visual y compone 4 hooks de runtime (`useMediaRuntime`, `useDictationRuntime`, `useConnectionsRuntime`, `useWindowOverlay`) junto con `MiniNotch`, `CarouselChrome`, `GlowLayer`, `RimGlow`, `ConcurrentBubbles`, `Dock` (`Ask AI` monocromático en barra principal + popover `"Más" / "More"` de 7 módulos), `SideNotch` (`No molestar del Notch` + `Stay Awake`), `ClipboardStrip` (preservando capturas PNG de Cámara en sesión) y `AgentApprovalCard`. Inicia con el escritorio despejado (`settingsModalOpen = false`), monta `<input type="file" multiple>` persistente para `File Tray` y oculta `ControlStudioDeck` en escritorio nativo. `ActionRing` (`Ring.tsx`) fue retirado de la UI.
- **Módulos del Notch (`src/components/modules/`):** `Home`, `Media` (`Music ↔ Lyrics ↔ Pill` automático por hover), `Audio`, `Camera` (selector `1:1 / 4:3 / 16:9` WYSIWYG + captura PNG real), `Tasks` (`Pomodoro`, `Water` SQLite `hydration_daily`, `File Tray`, `Todo/Notes`), `AskAi` (dictado inline), `Dev`.
- **Configuración Modular Bajo Demanda (`src/SettingsWindowRoot.tsx` + `src/components/SettingsPanel.tsx` + `src/components/settings/`):** Primitivas compartidas en `ui.tsx` y **11 pestañas en 4 grupos** (**Sistema:** `GeneralTab`, `SecurityTab`; **Notch:** `TopTab`, `SideTab`, `AppearanceTab`, `EyesTab`; **Voz y Controles:** `AudioSfxTab`, `DictationTab`, `ShortcutsRingTab`; **Integraciones:** `ConnectionsTab`, `AboutTab`; `AudioDictationTab.tsx` eliminado). En Tauri, la ventana `settings` (`960×680`) se crea bajo demanda y se destruye al cerrarse.
- **Conexiones de Producción (`src/components/settings/ConnectionsTab.tsx` + `connections/`):** 4 sub-pestañas de producción (**Bóveda IA**, **Puente Android**, **MCP y Agentes** y **Auditoría** vía `AuditSubTab.tsx`) con tabla de auditoría `table-fixed` compartida.
- **Optimización de Carga, Renderizado y Ciclo de Vida:** Carga diferida (`React.lazy` + `Suspense` + `useEverOpened`) de `SettingsModal` y `ClipboardStrip`, hibernación diferida WebGL2 con snapshot 2D estático `204×34` en reposo silencioso, `manualChunks` en `vite.config.ts` (`vendor-react`, `vendor-motion`, `vendor-icons`), `React.memo` en capas calientes (sin acoplar `GlowLayer` a `useI18n()`), `ResizeObserver` y pausa bajo `document.hidden`.

### Servidor de Desarrollo (`vite.config.ts`)
- Vite 8 puro en `http://127.0.0.1:3000` (`strictPort: true`, `import.meta.dirname`), lanzado automáticamente por `rust-windows/tauri.conf.json` (`beforeDevCommand: "npm run dev"`).
- No existe proxy Node/Express: todo el dictado SMART (STT) y `Ask AI` se ejecutan en Rust (`ai_service.rs` + clave DPAPI).

### Runtime Nativo Windows (`/rust-windows` · 102 tests declarados)
- **`main.rs` y `desktop_window.rs`:** Host Tauri v2, icono de bandeja del sistema actualizado en vivo al idioma activo (`apply_tray_menu_language` / `GetUserDefaultUILanguage()`, sin opción de DevTools de depuración), permisos de media en WebView2 para orígenes locales confiables (`configure_webview2_media_permissions`), estilos Win32 `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, `window_set_focusable` para `camera`/`ai`/`todo`/portapapeles, rastreador click-through a 60 Hz, listener de portapapeles y detección de `WTS_SESSION_LOCK`.
- **`ipc/` (modularizado por dominio):** Comandos IPC tipados con envoltorio `IpcEnvelope<T>` (incluidos `water_get_today`, `water_add`, `water_reset`), validación de Windows Hello en `notch_patch_settings` al desactivar `vaultPolicy.requireWindowsHello` y ejecución no bloqueante (`run_blocking_ipc`).
- **`storage.rs` y `vault.rs`:** Escritura atómica de `config.json` (`schemaVersion: 2`, retrocompatible con `ringConfig`/`open_ring` y con `language` sanitizado), base SQLite WAL (`luixiang.db`) con `hydration_daily` (poda > 90 días), `notifications`, IDs UUID canónicos, exclusión de portapapeles confidencial y bóveda DPAPI en Windows Credential Manager (`Zeroizing<String>`) + CredUI anclado + degradación segura sin Windows Hello.
- **`android_bridge.rs`, `bridge_server/`, `bridge_tls.rs` y `bridge_mdns.rs`:** Transporte serializado como `usb_adb` / `wifi_wss` / `bluetooth_rfcomm` (con alias legados `usb_adb_loopback` / `wifi_lan_wss` / `bluetooth`), servidor HTTP/WebSocket Axum modular en `:8765`, transporte Bluetooth Classic RFCOMM SPP (`bt_rfcomm.rs` + SDP), validación anti-CSWSH, certificado TLS P-256 autofirmado con clave privada cifrada en DPAPI (`lan-bridge.key.dpapi`), TLS 1.3 (`tokio-rustls`) y anuncio mDNS (`_luixiang._tcp.local`).
- **`mcp_server.rs`, `mcp_runtime/`, `mcp_client_config.rs` y `bin/luixiang_mcp.rs`:** Servidor Named Pipe modular protegido por DACL del SID de usuario, binario auxiliar `luixiang-mcp.exe` (`stdio` / `--hook-approve`), 13 permisos granulares (28 tools) e inyector atómico con respaldo `.bak` para 5 clientes.
- **`hardware_audio/`, `media_service.rs` y `lyrics_client.rs`:** Mezclador WASAPI modular por aplicación, Stay Awake (`SetThreadExecutionState`), telemetría CPU/RAM, cliente persistente GSMTC Now Playing y letras sincronizadas vía HTTPS allowlist (`lrclib.net`).
- **`ai_service.rs` y `hotkeys.rs`:** Cliente HTTPS nativo hacia Gemini (`Dictado SMART` y `Ask AI`) leyendo `luixiang/gemini_api` con `Zeroizing<String>` y header `x-goog-api-key`, redacción de claves `AIza...` (`redact_google_api_keys`) en errores HTTP, además de validación y registro `RegisterHotKey` sin colisiones.
- **`tauri.conf.json` + `scripts/run-tauri.mjs`:** Configuración de empaquetado que genera instaladores **WiX MSI** (`es-ES` y `en-US`) y **NSIS** (`currentUser`, selector `Spanish` / `English`) incluyendo `luixiang.exe` y `luixiang-mcp.exe`.

Para el detalle interno de **DeskDeck Android** (`DeskViewModel`, aislamiento de recomposición Compose, Keystore y Canvas a 60 fps), consulta [`../app-android/docs/ARCHITECTURE.md`](../app-android/docs/ARCHITECTURE.md).

---

## 3. Flujo Unificado de Comandos y Aprobaciones

Tanto una acción proveniente de **DeskDeck Android** como una invocación de un agente **MCP local** atraviesan la misma política en `command_bus.rs`:

1. **Validación de entrada y transporte:**
   - Android: `validate_bridge_request` (host loopback/RFC-1918, sin `Origin`, sin token en query string, TLS 1.3 obligatorio en LAN y Bearer token comparado en tiempo constante).
   - MCP: Named Pipe privado por `USER_SID`, inspección de cadena de procesos/firma (`is_script_runner_executable`) y verificación de que la herramienta esté activa en los 13 permisos.
2. **Evaluación de sensibilidad:**
   - Acciones críticas (`system_power`, `process_kill`, `delete_clear_items`, `capture_ocr`, `read_files_shelf`, `manage_plugins`, `run_quick_actions`) abren una tarjeta en el Notch con temporizador de **120 s**.
   - Si el espejo Android está activo, se transmite simultáneamente `agent_prompt` a DeskDeck; el primer canal en responder gana la carrera de forma atómica y emite `agent_prompt_resolved` para cerrar el otro.
   - Si Windows dispara `WTS_SESSION_LOCK`, toda aprobación pendiente se cancela al instante (`locked_out`).
3. **Auditoría sin payloads:**
   - Se registra en `connection_audit` únicamente `{ id, timestamp_utc_ms, channel, client_id, action_name, outcome }` con **0 bytes de argumentos o respuestas**.
