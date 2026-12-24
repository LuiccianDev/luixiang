# Security Policy

Security and local privacy are core principles of **Luixiang**. For the complete technical design of cryptographic, network, and storage controls, see [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md).

## Supported Versions

| Version | Status |
| :--- | :--- |
| `0.1.x` | Supported (`master` branch) |

## Reporting a Vulnerability

**Do not report security vulnerabilities in public issues.**

If you identify a security issue:

1. If **GitHub Security Advisories** is enabled on the repository, open a private report from the **Security → Advisories → Report a vulnerability** tab.
2. Otherwise, contact the maintainer (**`LuiccianDev`**) privately and include:
   - A description of the issue and affected component (`src/`, `rust-windows/`, or `app-android/`).
   - Minimal reproducible steps (without including credentials or real user data).
   - Estimated impact and a possible mitigation if known.

The goal is to acknowledge receipt as soon as possible and coordinate a fix before disclosing any details.

## Attack Surface and Key Controls

- **Credential Vault:** secrets are stored exclusively in Windows DPAPI (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`) with fail-closed **Windows Hello** verification; Android stores tokens in **Android Keystore (`AES-256-GCM`)**.
- **Android Bridge (opt-in):** disabled by default (`enabled = false`). Only accepts loopback (`127.0.0.1:8765`) over USB, **TLS 1.3 + `SHA-256` pinning** over Wi-Fi LAN (restricted to the Firewall `Private` profile), and first-frame NDJSON authentication over Bluetooth RFCOMM. Rejects `Origin` headers (anti-CSWSH) and `?token=` query parameters.
- **Local MCP Server (opt-in):** operates exclusively over `stdio` and a private Named Pipe with a `USER_SID` DACL, 13 permissions set to `OFF` by default, a `120 s` approval gate cancelled by `WTS_SESSION_LOCK`, and **0-byte** payload auditing.
- **Clipboard and File Privacy:** excludes sensitive password manager formats (`CONCEALED_CLIPBOARD_FORMATS`) and validates paths/URLs before opening external resources.
