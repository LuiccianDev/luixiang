## Summary

Concise description of what this PR changes and why.

Closes #

---

## Type of Change

- [ ] `fix`: Bug fix
- [ ] `feat`: New feature or widget
- [ ] `docs`: Documentation updates
- [ ] `refactor`: Internal refactoring
- [ ] `perf`: Performance improvement
- [ ] `ci`: CI/CD or workflow changes

---

## Checklist

- [ ] `cargo test --offline` and `cargo build --release --offline` pass.
- [ ] No external crates added beyond `windows = "0.58"`.
- [ ] Blocking I/O stays off `wnd_proc` (`ServiceBridge`), secrets use DPAPI (`ai.key`), and outbound URLs use `validate_https_url` / `validate_calendar_url`.
- [ ] Docs (`docs/configuration.md`, `README.md`) updated if flags or settings changed.

---

## Testing Done

- Commands or manual checks run (without local machine paths or secrets):
