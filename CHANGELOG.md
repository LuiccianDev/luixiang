# Changelog

Todos los cambios relevantes de **Luixiang** se documentan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

### Added

- Documentos de gobernanza raíz: `CHANGELOG.md`, `CONTRIBUTING.md` y `SECURITY.md`.
- Badges de versión, plataformas, stack y licencia en `README.md`.
- Página independiente `Notch y Shelf` (`DeskPageId.NOTCH_CONTROLS`) separada de `Agentes` (`DeskPageId.AGENTS_NOTCH`) en Android con migración automática en `DeskPreferencesRepository`.
- Previsualizaciones `@Preview` en `LuixiangPreviews.kt` cubriendo las 9 páginas activas (vertical y horizontal, oscuro y claro).

### Changed

- `README.md` reorganizado con estructura unificada sin secciones de subproyectos ni referencias redundantes.
- Fondo Dark OLED en Android actualizado a degradado perla rosado luminoso (`#FDF0F3` → `#000000`) con tinta oscura en cabecera superior y reloj/fecha.
- Limpieza visual en Android: cabecera `LUIXIANG` e ícono transparente `Tune` en `Home`, eliminación de sliders de volumen duplicados en `Home` (vertical y horizontal) y `Music`, eliminación de `← Overview`, badge `SPOTIFY` en `Music`, banner redundante en `Control Deck` y anillo de cuota `34%` (`QuotaRingCard`).

### Fixed

- Badge `STOPPED` en una sola línea y botón de ajustes solo con ícono `Tune` en `Live Charts`.
- Alias `"pause"` añadido en `MaterialIconCatalog.kt` para mostrar el ícono de pausa en `Media Playback` dentro de `Control Deck`.

---

## [0.1.0] - 2026-12-21

### Added

- **Luixiang Notch (Windows 10/11):** overlay nativo en Tauri v2 + Rust Win32 (`WS_EX_NOACTIVATE` + hit-regions a 60 Hz) con carcasa Notch/Isla flotante, React 19, Vite 8, Tailwind CSS v4 y Living Glow WebGL2 con hibernación en reposo.
- **Audio, Dictado e IA Nativa:** integración WASAPI/GSMTC, dictado SMART (STT) y `Ask AI` ejecutados exclusivamente en Rust (`ai_service.rs`) leyendo secretos cifrados en DPAPI con verificación **Windows Hello** fail-closed.
- **Servidor MCP Local:** binario `luixiang-mcp.exe` sobre `stdio` y Named Pipe privado con DACL por `USER_SID`, 13 permisos granulares desactivados por defecto, tarjetas de aprobación (`120 s` canceladas por `WTS_SESSION_LOCK`) y auditoría de 0 bytes de payload.
- **Puente DeskDeck v1.2:** sincronización opt-in mediante USB (`adb reverse`), Wi-Fi LAN (`wss://` TLS 1.3 + pinning `SHA-256` + QR efímero de 60 s) y Bluetooth Classic RFCOMM con autenticación en primer frame NDJSON.
- **Cliente Android (`app-android/`):** app Kotlin 2.4 + Jetpack Compose Material 3 con 8 páginas sincronizadas 1:1, shader ambiental AGSL adaptado a modo claro y oscuro, splash editorial y almacenamiento de tokens en Android Keystore (`AES-256-GCM`).
- **Identidad visual unificada:** íconos de Windows (`rust-windows/icons/`), interfaz web (`public/assets/luixiang-icon.png`, `favicon.ico`) y portada editorial (`public/assets/luixiang-logo-editorial.png`) sincronizados con el nuevo diseño de perfil de Android.
- **Licencia MIT:** archivo `LICENSE` añadido en la raíz.

### Changed

- Identificador de paquete Android (`applicationId`) actualizado a `com.luixiang.deskdeck` en `app-android/app/build.gradle.kts` y `scripts/run-android.mjs`.
- Metadatos unificados en `package.json` (`luixiang`), `rust-windows/Cargo.toml` y pestaña *Acerca de* (`Luixiang Studio`).
