<div align="center">
  <br />
  <img src="./public/assets/luixiang-logo-editorial.png" alt="Luixiang" width="144" height="144" />
  <br />
  <br />

  <h1>Luixiang</h1>

</div>

<div align="center">

![Version](https://img.shields.io/badge/version-0.1.0-111318?style=flat-square)
![Platforms](https://img.shields.io/badge/platforms-Windows%2010%2F11%20%C2%B7%20Android-2563EB?style=flat-square)
![Desktop](https://img.shields.io/badge/desktop-Tauri%20v2%20%C2%B7%20Rust%20%C2%B7%20React%2019-F59E0B?style=flat-square)
![Android](https://img.shields.io/badge/android-Kotlin%202.4%20%C2%B7%20Compose-10B981?style=flat-square)
[![License](https://img.shields.io/badge/license-MIT-8B5CF6?style=flat-square)](./LICENSE)

**Luixiang** integra un overlay Notch/Isla flotante nativo para Windows (audio WASAPI, dictado IA, b&oacute;veda DPAPI y servidor MCP local) con la consola t&aacute;ctil **DeskDeck** para Android (telemetr&iacute;a en vivo, control multimedia y aprobaci&oacute;n remota de agentes).

[Arquitectura](#arquitectura) &nbsp;&middot;&nbsp;
[Inicio R&aacute;pido](#inicio-r%C3%A1pido) &nbsp;&middot;&nbsp;
[Comandos](#comandos) &nbsp;&middot;&nbsp;
[Seguridad](#seguridad) &nbsp;&middot;&nbsp;
[Documentaci&oacute;n](#documentaci%C3%B3n) &nbsp;&middot;&nbsp;
[Contribuciones](#contribuciones) &nbsp;&middot;&nbsp;
[Changelog](#changelog)

</div>

---

## Arquitectura

Los componentes de escritorio y Android mantienen toolchains independientes (`npm`/`Cargo` y `Gradle`), comunicándose en tiempo real mediante **IPC Tauri v2** en Windows y el protocolo **DeskDeck v1.2** entre ambos dispositivos:

```mermaid
flowchart LR
  subgraph WIN["Windows 10/11: Luixiang Notch (src/ + rust-windows/)"]
    UI["Interfaz Web / WebView2\nReact 19 · Vite 8 · Tailwind v4 · WebGL"]
    RUST["Host Nativo Tauri v2 + Rust\nWASAPI · GSMTC · DPAPI · SQLite WAL"]
    MCP["Servidor MCP Local\nluixiang-mcp.exe · Named Pipe DACL · 28 tools"]
    UI <-->|"IPC nativeIpc.ts"| RUST
    RUST <--> MCP
  end

  subgraph BRIDGE["Puente DeskDeck v1.2 (Opt-in · 7 capacidades)"]
    USB["USB adb reverse\n127.0.0.1:8765"]
    WIFI["Wi-Fi LAN\nTLS 1.3 wss:// + QR 60 s"]
    BT["Bluetooth Classic RFCOMM\nSPP NDJSON + Auth 1er frame"]
  end

  subgraph AND["Android: DeskDeck (app-android/)"]
    CLIENT["DeskDeckClient + HostMonitorService\nKtor 3.1.2 · Keystore AES-256-GCM"]
    COMPOSE["Jetpack Compose Material 3\n9 paginas 1:1 · Arcos 240° 60 fps"]
    CLIENT <--> COMPOSE
  end

  RUST <--> USB <--> CLIENT
  RUST <--> WIFI <--> CLIENT
  RUST <--> BT <--> CLIENT
```

---

## Inicio Rápido

Requiere **Node.js 20+**, **Rust** con **MSVC Build Tools** (Windows) y **Android SDK** (solo para compilar `app-android/`).

```powershell
# 1. Instalar dependencias Web / Tauri
npm install

# 2. Escritorio Nativo Windows (Tauri v2 + Vite 8 HMR en http://127.0.0.1:3000)
npm run dev:desktop

# 3. Verificación por plataforma desde la raíz
npm run lint && npm run test && npm run build   # Frontend TS
npm run rust:check && npm run rust:test          # Host Rust Windows (requiere MSVC link.exe)
npm run android:test                             # DeskDeck Android (tests JVM/Robolectric)
npm run android:adb-reverse                      # Túnel USB adb reverse tcp:8765 tcp:8765
```

---

## Comandos

| Comando | Ámbito | Qué hace |
| :--- | :--- | :--- |
| `npm run dev` | Vite | Servidor Vite 8 HMR en `127.0.0.1:3000` (usado automáticamente por `dev:desktop`). |
| `npm run dev:desktop` | Windows | Compila `luixiang-mcp` en debug y lanza Tauri v2 dev desde `rust-windows/`. |
| `npm run lint` / `test` / `build` | Frontend TS | Typecheck (`tsc --noEmit`), tests unitarios (`engine` + `connections`) y build en `dist/`. |
| `npm run rust:check` / `rust:test` | Rust Windows | Comprobación y pruebas de `rust-windows/Cargo.toml`. |
| `npm run build:msi` / `nsis` / `installer` | Release Win | Genera instaladores WiX MSI (`es-ES`/`en-US`) y NSIS (`currentUser`) con `luixiang.exe` + `luixiang-mcp.exe`. |
| `npm run android:test` / `android:build` | Android | Ejecuta `:app:testDebugUnitTest` o `:app:assembleDebug` vía `scripts/run-android.mjs` (auto-detecta SDK y `debug.keystore`). |
| `npm run android:install` / `android:reinstall` | Android USB | Instala `:app:installDebug` en el teléfono conectado (`reinstall` desinstala antes si cambió la firma o el `applicationId`). |
| `npm run android:adb-reverse` / `android:stop` | Puente USB | Abre `adb reverse tcp:8765 tcp:8765` autodetectando `adb`, o detiene el daemon de Gradle (`--stop`) para liberar RAM. |

---

## Seguridad

- **Zero-Secrets en Frontend:** Sin inputs de API keys ni credenciales en `localStorage` o `config.json`. En Windows nativo, los secretos (`luixiang/gemini_api` y `luixiang/deskdeck_bridge_token`) viven cifrados en **DPAPI** con puerta **Windows Hello** fail-closed; el dictado SMART (STT) y `Ask AI` corren exclusivamente en Rust (`ai_service.rs`).
- **Puente Android Opt-In (3 transportes):** Apagado por defecto (`0` sockets). Soporta **USB (`adb reverse`)**, **Wi-Fi LAN (`wss://` TLS 1.3 + pinning `SHA-256` + QR 60 s)** —requiere perfil de red **Privado** y regla TCP `8765` en Firewall Windows (ver [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md))— y **Bluetooth Classic RFCOMM** con handshake NDJSON en primer frame. En Android, los tokens se cifran en **Android Keystore (`AES-256-GCM`)**.
- **Servidor MCP 100 % Local:** Cero puertos TCP; opera por `stdio` (`luixiang-mcp.exe`) ↔ Named Pipe privado con DACL por `USER_SID`, 13 permisos apagados por defecto, puerta de aprobación en el Notch (`120 s` + `WTS_SESSION_LOCK`) y auditoría de **0 bytes** de payload.

Para el protocolo de reporte privado de vulnerabilidades y el alcance completo, consulta [`SECURITY.md`](./SECURITY.md) y [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md).

---

## Documentación

| Documento | Contenido |
| :--- | :--- |
| [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | Arquitectura 3 capas web, host Tauri v2, `command_bus.rs` y relación con Android. |
| [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md) | Política Zero-Secrets, bóveda DPAPI, seguridad del Puente v1.2, MCP local y controles de verificación. |
| [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md) | **Fuente única de conexión y Firewall Windows** (perfil `Private` TCP `8765`, USB, Wi-Fi QR y Bluetooth RFCOMM). |
| [`docs/IPC_CONTRACTS.md`](./docs/IPC_CONTRACTS.md) | Comandos `invoke` y eventos `emit` entre `src/engine/nativeIpc.ts` y `rust-windows/src/ipc/`. |
| [`docs/PERSISTENCE_AND_STORAGE.md`](./docs/PERSISTENCE_AND_STORAGE.md) | Esquemas de `config.json`, SQLite WAL (`luixiang.db`), copias `.bak` y exclusiones. |
| [`docs/MCP_AND_AGENTS.md`](./docs/MCP_AND_AGENTS.md) | Los 13 permisos granulares, 28 herramientas, 5 clientes compatibles y tarjetas `120 s`. |
| [`docs/PACKAGING_AND_RELEASE.md`](./docs/PACKAGING_AND_RELEASE.md) | Empaquetado MSI/NSIS, firma Authenticode y checklist de release en Windows. |
| [`app-android/docs/BRIDGE_PROTOCOL.md`](./app-android/docs/BRIDGE_PROTOCOL.md) | **Contrato único del Puente v1.2** (REST, WebSocket `/ws`, eventos, comandos y Bluetooth RFCOMM). |
| [`app-android/docs/ARCHITECTURE.md`](./app-android/docs/ARCHITECTURE.md) | Topología MVVM Android, aislamiento de recomposiciones y prevención de ANR. |
| [`DESIGN.md`](./DESIGN.md) / [`AGENTS.md`](./AGENTS.md) | Constitución visual OLED/Liquid Glass y guía de ingeniería para escritorio (`app-android/DESIGN.md` y `app-android/AGENTS.md` para Android). |

---

## Contribuciones

Revisa [`CONTRIBUTING.md`](./CONTRIBUTING.md) para requisitos locales, flujo en `master` y comandos de verificación antes de enviar cambios.

---

## Changelog

Versión actual **`v0.1.0`**. El historial de cambios está en [`CHANGELOG.md`](./CHANGELOG.md).

---

## Licencia

Distribuido bajo la **Licencia MIT**. Consulta [`LICENSE`](./LICENSE) para más información.
