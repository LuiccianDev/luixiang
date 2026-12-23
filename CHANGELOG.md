# Changelog

Todos los cambios relevantes de **Luixiang** se documentan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

---

## [0.1.0] - 2026-12-23

### Added

- **Luixiang Notch (Windows 10/11):** overlay nativo en Tauri v2 + Rust Win32 (`WS_EX_NOACTIVATE` + hit-regions a 60 Hz) con carcasa Notch/Isla flotante, React 19, Vite 8, Tailwind CSS v4 y Living Glow WebGL2 con hibernación en reposo.
- **Audio, Dictado e IA Nativa:** integración WASAPI/GSMTC, dictado SMART (STT) y `Ask AI` ejecutados exclusivamente en Rust (`ai_service.rs`) leyendo secretos cifrados en DPAPI con verificación **Windows Hello** fail-closed.
- **Servidor MCP Local:** binario `luixiang-mcp.exe` sobre `stdio` y Named Pipe privado con DACL por `USER_SID`, 13 permisos granulares desactivados por defecto, tarjetas de aprobación (`120 s` canceladas por `WTS_SESSION_LOCK`) y auditoría de 0 bytes de payload.
- **Puente DeskDeck v1.2:** sincronización opt-in mediante USB (`adb reverse`), Wi-Fi LAN (`wss://` TLS 1.3 + pinning `SHA-256` + QR efímero de 60 s) y Bluetooth Classic RFCOMM con autenticación en primer frame NDJSON.
- **Cliente Android (`app-android/`):** app Kotlin 2.4 + Jetpack Compose Material 3 con 9 páginas sincronizadas 1:1, shader ambiental AGSL adaptado a modo claro y oscuro, splash editorial y almacenamiento de tokens en Android Keystore (`AES-256-GCM`).
- **Identidad visual unificada:** íconos de Windows (`rust-windows/icons/`), interfaz web (`public/assets/luixiang-icon.png`, `favicon.ico`) y portada editorial (`docs/assets/luixiang-logo-editorial.png`) sincronizados con el nuevo diseño de perfil de Android.
- **Gobernanza y licencia:** `LICENSE` (MIT), `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md` y badges de versión, plataformas, stack y licencia en `README.md`.
- Página independiente `Notch y Shelf` (`DeskPageId.NOTCH_CONTROLS`) separada de `Agentes` (`DeskPageId.AGENTS_NOTCH`) en Android con migración automática en `DeskPreferencesRepository`.
- Previsualizaciones `@Preview` en `LuixiangPreviews.kt` cubriendo las 9 páginas activas (vertical y horizontal, oscuro y claro).
- Suites automatizadas multi-stack: Vitest + React Testing Library (`happy-dom`) con cobertura V8 en frontend, pruebas unitarias JVM/Robolectric + Kover en Android y tests de integración Rust (`host_workflows.rs`, `mcp_pipe_security.rs`).
- Validación de paridad de contratos en CI (`npm run verify:contracts` mediante `scripts/check-ipc-contracts.mjs` y `scripts/check-bridge-contracts.mjs`).
- Tokens HMAC-SHA256 por dispositivo emparejado (`pairedDevices[].tokenHash`) y cierre inmediato de sesiones al revocar (`ActiveSessionRegistry`).

### Changed

- Identificador de paquete Android (`applicationId`) actualizado a `com.luixiang.deskdeck` en `app-android/app/build.gradle.kts` y `scripts/run-android.mjs` (sin plugin `google-services`).
- Metadatos unificados en `package.json` (`luixiang`), `rust-windows/Cargo.toml` y pestaña *Acerca de* (`Luixiang Studio`).
- `README.md` reorganizado con estructura unificada sin secciones de subproyectos ni referencias redundantes.
- Fondo Dark OLED en Android actualizado a degradado perla rosado luminoso (`#FDF0F3` → `#000000`) con tinta oscura en cabecera superior y reloj/fecha.
- Limpieza visual en Android: cabecera `LUIXIANG` e ícono transparente `Tune` en `Home`, eliminación de sliders de volumen duplicados en `Home` (vertical y horizontal) y `Music`, eliminación de `← Overview`, badge `SPOTIFY` en `Music`, banner redundante en `Control Deck` y anillo de cuota `34%` (`QuotaRingCard`).
- Optimización de rendimiento: fuentes en subsets Latin, `LazyMotion`, vistas `React.lazy`, hibernación WebGL2, ticker ligero `media:position`, arranque compacto/suspensión en fullscreen en Windows, y throttling de shader/backoff de IO en Android.
- Alineación de documentación IPC, MCP, Bridge v1.2, arquitectura y release.

### Fixed

- Badge `STOPPED` en una sola línea y botón de ajustes solo con ícono `Tune` en `Live Charts`.
- Alias `"pause"` añadido en `MaterialIconCatalog.kt` para mostrar el ícono de pausa en `Media Playback` dentro de `Control Deck`.
- Alertas CodeQL de ejecución de procesos corregidas usando `shell: false` en `scripts/run-tauri.mjs` y `scripts/run-android.mjs`.
- Eliminación de `backdrop-blur` anidado en el Notch y validación estricta de exit codes en runners y scripts de firma.
- Propietario explícito `O:<USER_SID>` en el SDDL del Named Pipe MCP para hosts Windows ejecutándose con privilegios elevados.
- Estabilización de condición de carrera en `DeskMacrosAndNotesCoordinatorTest`.

### Security

- Endurecimiento integral de 25 hallazgos de auditoría en host Rust, servidor MCP, Puente DeskDeck v1.2, cliente Android, instaladores y CI/CD (`docs/SECURITY_AND_VAULT.md`):
  - **Rust / Persistencia / IPC:** allowlists estrictas para `pairedDevices` y valores de `shell`, `sanitized_for_ipc()` en `notch_get_settings`, rechazo de `androidBridge`/`mcpServer` en `notch_patch_settings`, lease `HelloUnlockLease` y `WTS_SESSION_LOCK` en portapapeles/MCP, y supresión de vista previa en texto plano en `clipboard:entry_added` mientras está bloqueado.
  - **MCP local:** QoS anónimo y verificación de identidad/Authenticode en Named Pipe, concurrencia acotada (`Semaphore(16)`), cancelación por sesión, re-verificación de permisos tras la puerta de 120 s, `clear_always_allowed()` al desactivar permisos, lista ampliada de *script runners* y validación de esquemas en `notch_notify`.
  - **Bridge v1.2 (LAN / RFCOMM):** consumo atómico de sesión QR de un solo uso (tope 16 dispositivos), validación `is_allowed_lan_peer_ip`, `DefaultBodyLimit(64 KiB)` en `/api/shelf/push`, límites WebSocket `512 KiB` / `128 KiB`, límite NDJSON RFCOMM `512 KiB` (con timeout de auth de `5 s`), cifrado obligatorio Winsock (`SO_BTH_AUTHENTICATE`/`SO_BTH_ENCRYPT`), `AuthRateLimiter`, `notch_controls` + `WTS_SESSION_LOCK` en `system_power`/`process_kill`, identidad `PhoneStatus` derivada del peer autenticado y supresión mDNS de 1 s.
  - **Android:** `ACTION_SEND` precargado en `ShelfQuickSendCard` sin envío automático, `allowRestWhenPreview = false`, bloqueo de HTTP/REST en `BLUETOOTH_RFCOMM`, token enmascarado con `PasswordVisualTransformation` y `FLAG_SECURE`, `ArtworkModelResolver` restringido a `data:image/...;base64` (`≤ 256 KiB`), `BridgeOkHttpFactory` sin redirecciones ni DNS externo, y `10.0.2.2` limitado a builds `debug`.
  - **Instaladores y CI/CD:** eliminación de `netsh add rule` en NSIS `currentUser`, `Directory="SystemFolder"` en WiX, comillas simples seguras en preview PowerShell, `refs/tags/` + `commit_sha` inmutable + `environment: release` sin `--clobber` en `release.yml` (fallo cerrado sin secretos de firma salvo `allow_unsigned_prerelease: true`), `REQUIRE_WINDOWS_SIGNING=1` en `scripts/sign-windows.mjs` y guarda `refs/heads/master` en `bump-release.yml`.
