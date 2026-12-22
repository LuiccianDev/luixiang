# AGENTS.md — Guía de Ingeniería para Luixiang

Contexto arquitectónico, decisiones clave e invariantes de **Luixiang** para razonar con precisión sobre cualquier cambio. Para reglas específicas del cliente Android, consulta [`app-android/AGENTS.md`](./app-android/AGENTS.md).

---

## 1. Modelo Mental del Sistema y Fronteras

El repositorio une dos aplicaciones que comparten el contrato **DeskDeck Bridge v1.2**, manteniendo toolchains separados:

```text
src/ (React 19 + Vite 8)  ──IPC──▶  rust-windows/ (Tauri v2 + Win32)  ◀──Bridge v1.2──▶  app-android/ (Kotlin + Compose)
                                    luixiang.exe + luixiang-mcp.exe                      DeskDeckClient + HostMonitorService
```

| Zona | Propósito | Frontera Clave |
| :--- | :--- | :--- |
| `src/config/` y `src/engine/` | Contratos, i18n (`src/i18n/`), motores puros y adaptador `nativeIpc.ts` | Lógica pura testeable en Vitest (`node` por defecto; `// @vitest-environment happy-dom` en módulos DOM) sin requerir `window.__TAURI__` real. |
| `src/components/`, `src/hooks/` y `src/app/` | UI del Notch (7 vistas), Dock, 11 pestañas de Configuración (4 sub-pestañas en Conexiones), runtimes y persistencia | Consume motores e IPC; las pantallas pesadas (`SettingsModal`, `ClipboardStrip`) cargan con `React.lazy`. Tests automáticos `*.test.{ts,tsx}` en Vitest + `happy-dom` + React Testing Library (`src/test/setup.ts`). |
| `vite.config.ts` | Servidor Vite 8 HMR (`127.0.0.1:3000`, `strictPort`) y build `dist/` | Alimenta `npm run dev:desktop` en Tauri v2 (`import.meta.dirname`, chunks `vendor-react`/`motion`/`icons`). |
| `rust-windows/` | Host nativo Win32, persistencia, DPAPI, MCP y Bridge ([`rust-windows/README.md`](./rust-windows/README.md)) | Posee todo acceso a secretos, hardware (WASAPI/GSMTC/WMI), sockets y Named Pipes. |
| `scripts/` | Runners multiplataforma `run-tauri.mjs` y `run-android.mjs` | Tauri CLI ejecuta `beforeDevCommand`/`beforeBuildCommand` desde la raíz; `run-android.mjs` autodetecta `%LOCALAPPDATA%\Android\Sdk` y `adb`. |
| `docs/` | 7 guías transversales de arquitectura, seguridad, Firewall/conexión, IPC, BD, MCP y release | Fuente única por tema para evitar instrucciones duplicadas o contradictorias. |

---

## 2. Decisiones Arquitectónicas y Razonamiento

- **Por qué el overlay usa `WS_EX_NOACTIVATE` + hit-regions a 60 Hz (`desktop_window.rs`):** El Notch flota sobre juegos o editores; robar foco al pasar o pulsar controles multimedia rompería la escritura del usuario. Solo activa foco (`window_set_focusable`) en vistas con teclado explícito (`Ask AI`, `Todo`, `Face Camera` persistente, `Clipboard`) y coordina un puente de hover entre el Notch y el Dock flotante.
- **Por qué no usar `window.alert`/`confirm`/`open` ni `<picture>`/`backdrop-blur` anidado:** Al operar como ventana transparente sin foco, los diálogos nativos del navegador bloquean la interactividad; en su lugar se usan paneles inline. Igualmente, apilar `backdrop-blur` dentro de `.notch-inner-clip` degrada composición DWM, y `shellStyle === 'notch'` omite bordes exteriores para fundirse con el bisel superior.
- **Por qué la ventana `settings` (`960×680`) se crea bajo demanda y WebGL hiberna:** Mantener un segundo WebView2 vivo o un contexto WebGL2 activo en reposo silencioso consume RAM/GPU de forma constante. Por eso la ventana `settings` se destruye al cerrar (sincronizando vía `settingsBridge.ts`), `LivingGlowLayer` renderiza en FBO a 1/4 de resolución (3 planos/px sin `pow()`, sin suscribirse a `useI18n()`) e hiberna tras 10–15 s a un snapshot 2D (`204×34`).
- **Por qué `luixiang-mcp` no va en `externalBin` (`rust-windows/tauri.conf.json`):** `Cargo.toml` ya declara ambos `[[bin]]` (`luixiang` y `luixiang-mcp`), por lo que Tauri v2 los empaqueta juntos automáticamente; añadirlo a `externalBin` provoca colisión `ICE30` en WiX (`light.exe`).
- **Por qué `ConnectionsTab.tsx` expone exactamente 4 sub-pestañas y `Ring.tsx` está retirado:** La producción mantiene únicamente *Bóveda IA*, *Puente Android*, *MCP y Agentes* y *Auditoría* (sin simuladores `Sandbox`), mientras `storage.rs` conserva deserialización retrocompatible de campos legados (`ringConfig`, `open_ring`) para no invalidar `config.json` existentes.

---

## 3. Invariantes de Seguridad (Zero-Secrets y Mínimo Privilegio)

Toda modificación de seguridad debe alinearse con [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md):

1. **Los secretos permanecen fuera del WebView y fuera del frontend:** Las claves API y tokens nunca se ingresan en React ni se persisten en `localStorage` o `config.json`. En escritorio nativo se capturan vía `CredUI` en DPAPI (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`), se leen en Rust con `Zeroizing<String>` (enviando Gemini solo por header `x-goog-api-key` y redactando `AIza...` en errores) y se protegen con **Windows Hello fail-closed** (incluso al intentar desactivar `vaultPolicy.requireWindowsHello`).
2. **El Puente Android y el Servidor MCP arrancan apagados (`enabled = false`):**
   - **Puente (`rust-windows/src/bridge_server/`):** Solo acepta loopback en USB (`127.0.0.1:8765`), exige TLS 1.3 + pinning `SHA-256` en Wi-Fi LAN (regla de Firewall restringida al perfil `Private`), exige primer frame `auth` en Bluetooth RFCOMM (`bt_rfcomm.rs`) y rechaza todo header `Origin` (anti-CSWSH) o `?token=` en URL.
   - **MCP (`mcp_runtime/`):** Opera exclusivamente sobre `stdio` (`luixiang-mcp.exe`) y Named Pipe privado con DACL del `USER_SID`, 13 permisos en `OFF` por defecto (`delete_clear_items` exige al menos 1 permiso de lectura), verificación Authenticode / advertencia de *script runners* y puerta de aprobación `120 s` cancelada por `WTS_SESSION_LOCK`.
3. **Privacidad de datos:** Se excluyen del portapapeles los formatos de gestores de contraseñas (`CONCEALED_CLIPBOARD_FORMATS`), se validan rutas locales/URLs (`classify_and_validate_open_target`) y `connection_audit` registra **0 bytes** de payload.

---

## 4. Verificación y Diseño

- **UI Web/Escritorio:** Seguir [`DESIGN.md`](./DESIGN.md), Tailwind CSS v4 (`src/index.css`), accesibilidad semántica (`focus-visible`, `aria-label`, `prefers-reduced-motion`) y cambios quirúrgicos sin refactorizar código no relacionado.
- **Puerta de calidad antes de cerrar cambios:**

```powershell
# Frontend TypeScript (Vitest: node + happy-dom, descubrimiento automático src/**/*.test.{ts,tsx})
npm run lint
npx tsc --noEmit --noUnusedLocals --noUnusedParameters
npm run test
npm run test:coverage
npm run build

# Host Nativo Rust (lib + luixiang_mcp)
npm run rust:check
npm run rust:test

# Si se modifica app-android/ (tests JVM/Robolectric)
npm run android:test
```

- **Firewall durante pruebas LAN (`npm run dev:desktop`):** Los binarios en `rust-windows\target\debug\` sin firmar pueden generar reglas `Action = Block` en Windows Defender Firewall si se cancela el aviso. Consulta [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md) para depurar reglas y limpiarlas al pasar a MSI/NSIS.
- **Archify:** Uso estrictamente bajo demanda explícita del usuario; salida en `docs/archify/`.
