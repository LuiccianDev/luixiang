# Política de Seguridad

La seguridad y privacidad local son principios centrales de **Luixiang**. Para el diseño técnico completo de controles criptográficos, red y almacenamiento, consulta [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md).

## Versiones Soportadas

| Versión | Estado |
| :--- | :--- |
| `0.1.x` | Soportada (rama `master`) |

## Cómo Reportar una Vulnerabilidad

**No publiques vulnerabilidades de seguridad en issues públicos.**

Si identificas un fallo de seguridad:

1. Si el repositorio cuenta con **GitHub Security Advisories** habilitado, abre un reporte privado desde la pestaña **Security → Advisories → Report a vulnerability**.
2. En caso contrario, contacta de forma privada al mantenedor (**`LuiccianDev`**) incluyendo:
   - Descripción del problema y componente afectado (`src/`, `rust-windows/` o `app-android/`).
   - Pasos reproducibles mínimos (sin incluir credenciales ni datos reales).
   - Impacto estimado y posible mitigación si la conoces.

El objetivo es confirmar recepción lo antes posible y coordinar una corrección antes de divulgar cualquier detalle.

## Superficie y Controles Clave

- **Bóveda de credenciales:** secretos almacenados exclusivamente en Windows DPAPI (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`) con verificación **Windows Hello** fail-closed; Android almacena tokens en **Android Keystore (`AES-256-GCM`)**.
- **Puente Android (opt-in):** desactivado por defecto (`enabled = false`). Solo acepta loopback (`127.0.0.1:8765`) en USB, **TLS 1.3 + pinning `SHA-256`** en Wi-Fi LAN (restringido al perfil `Private` del Firewall) y autenticación en primer frame NDJSON en Bluetooth RFCOMM. Rechaza headers `Origin` (anti-CSWSH) y `?token=` en URL.
- **Servidor MCP local (opt-in):** opera exclusivamente sobre `stdio` y Named Pipe privado con DACL del `USER_SID`, 13 permisos en `OFF` por defecto, puerta de aprobación de `120 s` cancelada por `WTS_SESSION_LOCK` y auditoría de **0 bytes** de payload.
- **Privacidad de portapapeles y archivos:** exclusión de formatos sensibles de gestores de contraseñas (`CONCEALED_CLIPBOARD_FORMATS`) y validación de rutas/URLs antes de abrir recursos externos.
