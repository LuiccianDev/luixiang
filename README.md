<div align="center">
  <br />
  <img src="./public/assets/luixiang-logo-editorial.png" alt="Luixiang" width="144" height="144" />
  <br />
  <br />

  <h1>Luixiang Monorepo</h1>

  <p>
    <strong>v0.1.0</strong> &nbsp;&middot;&nbsp;
    Windows 10/11 (<code>Tauri v2</code> &middot; <code>Rust Win32</code> &middot; <code>React 19</code> &middot; <code>Vite 8</code>) &nbsp;&middot;&nbsp;
    Android Companion (<code>app-android/</code> &middot; <code>Kotlin 2.4</code> &middot; <code>Jetpack Compose</code> &middot; <code>Ktor 3.1</code>)
  </p>

  <p>
    Monorepo unificado que integra <strong>Luixiang Desktop Notch Studio</strong> (overlay Notch/Isla para Windows, audio WASAPI, dictado IA, b&oacute;veda DPAPI y servidor MCP local) con <strong>DeskDeck</strong> (consola t&aacute;ctil Android en <code>app-android/</code> para telemetr&iacute;a en vivo, control multimedia y aprobaci&oacute;n remota de agentes).
  </p>

  <p>
    <a href="#arquitectura">Arquitectura</a> &nbsp;&middot;&nbsp;
    <a href="#inicio-r%C3%A1pido">Inicio R&aacute;pido</a> &nbsp;&middot;&nbsp;
    <a href="#comandos">Comandos</a> &nbsp;&middot;&nbsp;
    <a href="#subproyectos">Subproyectos</a> &nbsp;&middot;&nbsp;
    <a href="#seguridad-y-puente-v12">Seguridad y Puente</a> &nbsp;&middot;&nbsp;
    <a href="#documentaci%C3%B3n">Documentaci&oacute;n</a>
  </p>
  <br />
</div>

---

## Arquitectura

Los subproyectos mantienen sus toolchains independientes (`npm`/`Cargo` en raíz y `Gradle` en `app-android/`) comunicándose en tiempo real mediante **IPC Tauri v2** en escritorio y el protocolo **DeskDeck v1.2** entre Windows y Android:

```mermaid
flowchart LR
  subgraph WIN["Raiz + rust-windows/: Luixiang Desktop Notch Studio (Windows 10/11)"]
    UI["Estudio Web / WebView2\nReact 19 · Vite 8 · Tailwind v4 · WebGL"]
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

  subgraph AND["app-android/: DeskDeck Android (Kotlin)"]
    CLIENT["DeskDeckClient + HostMonitorService\nKtor 3.1.2 · Keystore AES-256-GCM"]
    COMPOSE["Jetpack Compose Material 3\n8 paginas 1:1 · Arcos 240° 60 fps"]
    CLIENT <--> COMPOSE
  end

  RUST <--> USB <--> CLIENT
  RUST <--> WIFI <--> CLIENT
  RUST <--> BT <--> CLIENT
```

---

## Inicio Rápido

```powershell
# 1. Instalar dependencias Web / Tauri (Node.js 20+)
npm install

# 2. Escritorio Nativo Windows (Tauri v2 + Vite 8 HMR en http://127.0.0.1:3000)
npm run dev:desktop

# 3. Verificación por plataforma desde la raíz
npm run lint && npm run test && npm run build   # Frontend TS (56 tests)
npm run rust:check && npm run rust:test          # Host Rust Windows (requiere MSVC link.exe)
npm run android:test                             # DeskDeck Android (111 tests JVM/Robolectric)
npm run android:adb-reverse                      # Túnel USB adb reverse tcp:8765 tcp:8765
```

---

## Comandos

| Comando | Ámbito | Qué hace |
| :--- | :--- | :--- |
| `npm run dev` | Vite | Servidor Vite 8 HMR en `127.0.0.1:3000` (usado automáticamente por `dev:desktop`). |
| `npm run dev:desktop` | Windows | Compila `luixiang-mcp` en debug y lanza Tauri v2 dev desde `rust-windows/`. |
| `npm run lint` / `test` / `build` | Frontend TS | Typecheck (`tsc --noEmit`), **56 tests** (`engine` + `connections`) y build en `dist/`. |
| `npm run rust:check` / `rust:test` | Rust Windows | Comprobación y pruebas de `rust-windows/Cargo.toml` (**102 pruebas declaradas**). |
| `npm run build:msi` / `nsis` / `installer` | Release Win | Genera instaladores WiX MSI (`es-ES`/`en-US`) y NSIS (`currentUser`) con `luixiang.exe` + `luixiang-mcp.exe`. |
| `npm run android:test` / `android:build` | Android | Ejecuta `:app:testDebugUnitTest` (**111 tests**) o `:app:assembleDebug` vía `scripts/run-android.mjs` (auto-detecta SDK y `debug.keystore`). |
| `npm run android:install` / `android:reinstall` | Android USB | Instala `:app:installDebug` en el teléfono conectado (`reinstall` desinstala antes si cambió la firma debug). |
| `npm run android:adb-reverse` / `android:stop` | Puente USB | Abre `adb reverse tcp:8765 tcp:8765` autodetectando `adb`, o detiene el daemon de Gradle (`--stop`) para liberar RAM. |

---

## Subproyectos

| Carpeta | Tecnología | Responsabilidad | Portada dedicada |
| :--- | :--- | :--- | :--- |
| **Raíz (`src/`)** | React 19, Vite 8, Tailwind v4 | Interfaz del Notch/Isla, Dock flotante, WebGL Living Glow, 11 pestañas de Configuración (4 sub-pestañas en Conexiones) e i18n EN/ES. | Este README + [`AGENTS.md`](./AGENTS.md) |
| **[`rust-windows/`](./rust-windows/README.md)** | Tauri v2, Rust, Win32/WinRT, SQLite WAL | Overlay sin foco intrusivo (`WS_EX_NOACTIVATE`), audio WASAPI, GSMTC, Gemini nativo, bóveda DPAPI + Windows Hello, puente Android y servidor MCP local. | [`rust-windows/README.md`](./rust-windows/README.md) |
| **[`app-android/`](./app-android/README.md)** | Kotlin 2.4.21, Compose Material 3, Ktor 3.1.2 | App compañera **DeskDeck**: 8 páginas sincronizadas 1:1, medidores 240° a 60 fps, mezclador remoto, aprobaciones de agentes, QR 60 s y Bluetooth RFCOMM. | [`app-android/README.md`](./app-android/README.md) |

---

## Seguridad y Puente v1.2

- **Zero-Secrets en Frontend:** Sin inputs de API keys ni credenciales en `localStorage` o `config.json`. En Windows nativo, los secretos (`luixiang/gemini_api` y `luixiang/deskdeck_bridge_token`) viven cifrados en **DPAPI** con puerta **Windows Hello** fail-closed; el dictado SMART (STT) y `Ask AI` corren exclusivamente en Rust (`ai_service.rs`).
- **Puente Android Opt-In (3 transportes):** Apagado por defecto (`0` sockets). Soporta **USB (`adb reverse`)**, **Wi-Fi LAN (`wss://` TLS 1.3 + pinning `SHA-256` + QR 60 s)** —requiere perfil de red **Privado** y regla TCP `8765` en Firewall Windows (ver [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md))— y **Bluetooth Classic RFCOMM** con handshake NDJSON en primer frame. En Android, los tokens se cifran en **Android Keystore (`AES-256-GCM`)**.
- **Servidor MCP 100 % Local:** Cero puertos TCP; opera por `stdio` (`luixiang-mcp.exe`) ↔ Named Pipe privado con DACL por `USER_SID`, 13 permisos apagados por defecto, puerta de aprobación en el Notch (`120 s` + `WTS_SESSION_LOCK`) y auditoría de **0 bytes** de payload.

---

## Documentación

### Documentación del Monorepo (`docs/` y Raíz)

| Documento | Contenido |
| :--- | :--- |
| [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | Arquitectura 3 capas web, host Tauri v2, `command_bus.rs` y relación con `app-android/`. |
| [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md) | Política Zero-Secrets, bóveda DPAPI, seguridad del Puente v1.2, MCP local y controles de verificación. |
| [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md) | **Fuente única de conexión y Firewall Windows** (perfil `Private` TCP `8765`, USB, Wi-Fi QR y Bluetooth RFCOMM). |
| [`docs/IPC_CONTRACTS.md`](./docs/IPC_CONTRACTS.md) | Comandos `invoke` y eventos `emit` entre `src/engine/nativeIpc.ts` y `rust-windows/src/ipc/`. |
| [`docs/PERSISTENCE_AND_STORAGE.md`](./docs/PERSISTENCE_AND_STORAGE.md) | Esquemas de `config.json`, SQLite WAL (`luixiang.db`), copias `.bak` y exclusiones. |
| [`docs/MCP_AND_AGENTS.md`](./docs/MCP_AND_AGENTS.md) | Los 13 permisos granulares, 28 herramientas, 5 clientes compatibles y tarjetas `120 s`. |
| [`docs/PACKAGING_AND_RELEASE.md`](./docs/PACKAGING_AND_RELEASE.md) | Empaquetado MSI/NSIS, firma Authenticode y checklist de release en Windows. |
| [`DESIGN.md`](./DESIGN.md) / [`AGENTS.md`](./AGENTS.md) | Constitución visual OLED/Liquid Glass y guía de ingeniería para agentes/desarrolladores. |

### Documentación de Subproyectos

| Documento | Contenido |
| :--- | :--- |
| [`rust-windows/README.md`](./rust-windows/README.md) | Módulos, binarios y compilación del host nativo Tauri v2 + Rust. |
| [`app-android/README.md`](./app-android/README.md) | Portada completa de **DeskDeck Android**, las 8 páginas sincronizadas y build Gradle. |
| [`app-android/docs/BRIDGE_PROTOCOL.md`](./app-android/docs/BRIDGE_PROTOCOL.md) | **Contrato único del Puente v1.2** (REST, WebSocket `/ws`, eventos, comandos y Bluetooth RFCOMM). |
| [`app-android/docs/ARCHITECTURE.md`](./app-android/docs/ARCHITECTURE.md) | Topología MVVM Android, aislamiento de recomposiciones y prevención de ANR. |
| [`app-android/DESIGN.md`](./app-android/DESIGN.md) / [`app-android/AGENTS.md`](./app-android/AGENTS.md) | Sistema visual Claro Ivory / Oscuro OLED y estándares técnicos de Compose/Ktor. |

---

## Estructura del Monorepo

```text
luixiang/
├── README.md · AGENTS.md · DESIGN.md   # Portada, guía de ingeniería y diseño de escritorio
├── package.json · vite.config.ts
├── docs/                               # 7 guías transversales (arquitectura, seguridad, Firewall/conexión, IPC, BD, MCP, release)
├── scripts/                            # run-tauri.mjs (Windows Tauri CLI) + run-android.mjs (Gradle & adb reverse)
├── src/                                # Frontend React 19 (config/, i18n/, hooks/, engine/, components/)
├── rust-windows/                       # Host Tauri v2 + Win32 (README.md, Cargo.toml, tauri.conf.json, src/)
└── app-android/                        # DeskDeck Android Kotlin/Compose (README.md, AGENTS.md, DESIGN.md, docs/, app/)
```
