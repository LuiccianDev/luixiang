# Contributing Guide

Thank you for contributing to **Luixiang**. This guide summarizes the workflow, local requirements, and mandatory checks before integrating changes.

## Prerequisites

- **Node.js 20+** and `npm`
- **Rust** (MSVC toolchain) and **Visual Studio 2022 Build Tools** with the C++ workload to compile `rust-windows/`
- **Android SDK** (optional, required only to build or test `app-android/`)
- **Git**

## Local Setup

```powershell
git clone https://github.com/LuiccianDev/luixiang.git
cd luixiang
npm install
npm run dev:desktop
```

## Branching and Commit Workflow

- The repository's primary branch is **`master`**.
- Create descriptive branches for medium or large changes (for example: `feat/bridge-telemetry`, `fix/tray-scaling`, `docs/security-guide`).
- Use clear commit messages following [Conventional Commits](https://www.conventionalcommits.org/):
  - `feat(...)`: new functionality
  - `fix(...)`: bug fix
  - `docs(...)`: documentation changes
  - `chore(...)`: maintenance, configuration, or assets

## Security and Design Rules

- **Zero-Secrets in Frontend:** never add API keys, tokens, or credentials to `src/`, `localStorage`, or `config.json`. All secrets live in DPAPI (Windows) or Android Keystore (`AES-256-GCM`).
- **Minimal, Focused Changes:** keep each PR scoped to a single concrete objective without unrelated refactors.
- **Language and i18n:** when adding user-visible UI text, maintain exact parity between `src/i18n/es.ts` and `src/i18n/en.ts`.

## Mandatory Verification

Run the commands matching the modified area before opening or merging changes:

```powershell
# Frontend TypeScript (lint, strict types, tests, and build)
npm run lint
npx tsc --noEmit --noUnusedLocals --noUnusedParameters
npm run test
npm run build

# Native Rust host (requires MSVC link.exe in PATH or Developer Shell)
npm run rust:check
npm run rust:test

# Android client (if app-android/ is modified)
npm run android:test
```

## Documentation

If your changes affect IPC commands, persistence schemas, MCP permissions, or the bridge protocol, update the corresponding guide in `docs/` or `app-android/docs/` and record visible changes in [`CHANGELOG.md`](./CHANGELOG.md).
