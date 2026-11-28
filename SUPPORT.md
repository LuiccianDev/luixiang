# Support and Community Help

Resources for installing, configuring, and troubleshooting **Luixiang** by **Luiccian**.

---

## Where to Start

Before opening an issue, review the documentation:

1. **[Getting Started](docs/getting-started.md):** Build, launch, and learn the core notch interactions and hotkeys.
2. **[Troubleshooting Guide](docs/troubleshooting.md):** Solutions for single-instance launches, hotkey conflicts, fullscreen hiding, OCR language packs, and Gemini errors.
3. **[Configuration Reference](docs/configuration.md):** Complete reference for CLI flags, hotkeys, `%LOCALAPPDATA%\Luixiang` files, and `settings.txt` keys.
4. **[Architecture Overview](docs/architecture.md):** Rendering pipeline, `ServiceBridge` concurrency model, and DPAPI security boundaries.

---

## Community Channels

- **General Questions and Ideas:** Use **GitHub Discussions** for configuration questions, widget ideas, and workflow feedback.
- **Bug Reports:** Open a [Bug Report](.github/ISSUE_TEMPLATE/bug_report.md) with your Windows build, display scaling, monitor count, and reproduction steps.
- **Feature Requests:** Open a [Feature Request](.github/ISSUE_TEMPLATE/feature_request.md) describing the desired notch page, widget, or Windows API integration.
- **Security Issues:** Report vulnerabilities privately following [SECURITY.md](SECURITY.md) rather than opening a public issue.

---

## Quick Diagnostic Checks

Verify local state and Direct2D rendering from PowerShell in the repository root:

```powershell
# Confirm local data directory contents (never share ai.key)
Get-ChildItem "$env:LOCALAPPDATA\Luixiang"

# Export headless Direct2D PNG previews and assets/luixiang.ico
.\target\debug\luixiang.exe --export-previews previews
```
