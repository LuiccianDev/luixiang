## Summary

<!-- Describe what this PR changes and why. -->

## Type of Change

- [ ] `feat`: New feature
- [ ] `fix`: Bug fix
- [ ] `docs`: Documentation only
- [ ] `ci`: CI/CD or workflow change
- [ ] `refactor` / `test` / `chore`: Internal improvement

## Checklist

- [ ] PR title follows Conventional Commits (`feat: ...`, `fix: ...`, `ci: ...`, etc.)
- [ ] Zero-Secrets maintained: no API keys, tokens, or secrets in `src/`, `localStorage`, or `config.json`
- [ ] Frontend checks pass (`npm run lint`, `npx tsc --noEmit --noUnusedLocals --noUnusedParameters`, `npm run test`, `npm run build`) if TypeScript changed
- [ ] Rust checks pass (`npm run rust:check`, `npm run rust:test`) if `rust-windows/` changed
- [ ] Android tests pass (`npm run android:test`) if `app-android/` changed
- [ ] Documentation (`README.md`, `AGENTS.md`, `docs/`, `CHANGELOG.md`) updated if IPC, persistence, MCP, or Bridge v1.2 changed
