## Summary

Concise description of what this PR accomplishes and why it is needed.

Closes #

---

## Type of Change

- [ ] `fix`: Bug fix
- [ ] `feat`: New feature, widget, or platform adapter
- [ ] `docs`: Documentation updates or additions
- [ ] `refactor`: Internal refactoring without observable behavior changes
- [ ] `perf`: Rendering or worker performance improvement
- [ ] `ci`: GitHub Actions or repository automation changes

---

## Checklist

- [ ] `cargo test --offline` passes with zero failures.
- [ ] `cargo build --release --offline` builds cleanly.
- [ ] No external crates added beyond `windows = "0.58"` in `Cargo.toml`.
- [ ] No blocking WinRT `.get()`, CoreAudio, OCR, Bluetooth enumeration, or HTTPS calls on the Win32 `wnd_proc` thread (routed through `ServiceBridge`).
- [ ] Secrets are protected with Windows DPAPI (`ai.key`) and never written to `settings.txt`, logs, or URL query strings.
- [ ] Any outbound URL is validated with `validate_https_url` or `validate_calendar_url`.
- [ ] `D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE` is preserved on `ID2D1DCRenderTarget` layered surfaces.
- [ ] Any new `settings.txt` key or CLI flag is documented in `docs/configuration.md`.
- [ ] Preview PNGs were verified via `--export-previews` if UI rendering changed.
- [ ] `check_docs.py --repo-root .` passes with zero findings if Markdown files were changed.

---

## Testing Done

Describe how changes were verified (Windows build, monitor DPI/scale configurations, unit tests, `--export-previews`).
