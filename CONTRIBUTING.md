# Guía de Contribución

Gracias por contribuir a **Luixiang**. Esta guía resume el flujo de trabajo, los requisitos locales y las comprobaciones obligatorias antes de integrar cambios.

## Requisitos Previos

- **Node.js 20+** y `npm`
- **Rust** (toolchain MSVC) y **Visual Studio 2022 Build Tools** con carga de trabajo C++ para compilar `rust-windows/`
- **Android SDK** (opcional, requerido únicamente para compilar o probar `app-android/`)
- **Git**

## Configuración Local

```powershell
git clone https://github.com/LuiccianDev/luixiang.git
cd luixiang
npm install
npm run dev:desktop
```

## Flujo de Ramas y Commits

- La rama principal del repositorio es **`master`**.
- Crea ramas descriptivas para cambios medianos o grandes (por ejemplo: `feat/bridge-telemetry`, `fix/tray-scaling`, `docs/security-guide`).
- Usa mensajes de commit claros siguiendo [Conventional Commits](https://www.conventionalcommits.org/):
  - `feat(...)`: nueva funcionalidad
  - `fix(...)`: corrección de error
  - `docs(...)`: cambios de documentación
  - `chore(...)`: mantenimiento, configuración o recursos

## Reglas de Seguridad y Diseño

- **Zero-Secrets en frontend:** nunca agregues claves API, tokens ni credenciales en `src/`, `localStorage` ni `config.json`. Todo secreto vive en DPAPI (Windows) o Android Keystore (`AES-256-GCM`).
- **Cambios mínimos y enfocados:** mantén cada PR limitado a un objetivo concreto sin refactorizaciones no relacionadas.
- **Idioma e i18n:** si añades texto visible en la interfaz, mantén paridad exacta entre `src/i18n/es.ts` y `src/i18n/en.ts`.

## Verificación Obligatoria

GitHub Actions (`.github/workflows/ci.yml`) ejecuta automáticamente todas estas comprobaciones en cada pull request y push a `master` mediante los jobs paralelos `manifests`, `typescript`, `rust` y `android`, agregados en el check requerido `CI Gate` (`ci-gate`). Además, ejecuta localmente los comandos correspondientes al área modificada antes de abrir o mergear cambios:

```powershell
# Frontend TypeScript (lint, strict types, tests y build)
npm run lint
npx tsc --noEmit --noUnusedLocals --noUnusedParameters
npm run test
npm run build

# Host nativo Rust (requiere MSVC link.exe en PATH o Developer Shell)
npm run rust:check
npm run rust:test

# Cliente Android (si se modifica app-android/)
npm run android:test
```

## Documentación

Si tus cambios afectan comandos IPC, esquemas de persistencia, permisos MCP o el protocolo del puente, actualiza la guía correspondiente en `docs/` o `app-android/docs/` y registra los cambios visibles en [`CHANGELOG.md`](./CHANGELOG.md).
