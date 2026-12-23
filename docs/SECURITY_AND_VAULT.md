# SECURITY_AND_VAULT.md — Modelo de Seguridad, Bóveda DPAPI y Auditoría Zero-Payload

Fuente única de controles de seguridad de **Luixiang** en la interfaz WebView (`src/`), el host nativo Windows (`rust-windows/`), el Puente Android v1.2 (**DeskDeck** en `app-android/`) y el servidor **MCP local**.

---

## 1. Zero Secrets en Frontend (`src/`)

1. **Sin credenciales en UI ni almacenamiento web:** no existen inputs de API keys en React ni secretos guardados en `localStorage`, `sessionStorage`, cookies o `config.json`.
2. **Solo referencias de slot:** `Configuración › Conexiones › Bóveda IA` opera únicamente con nombres de slot (`luixiang/gemini_api`) y metadatos (`linked` / `revoked`).
3. **Dictado STT y Ask AI exclusivamente en Rust:** fuera de Tauri (`!isNativeDesktop()`), `transcribeAudioViaApi` rechaza la operación limpiamente sin invocar proxies externos ni leer claves en el navegador.

---

## 2. Bóveda Windows (Credential Manager + DPAPI + Windows Hello)

Todas las credenciales de producción en Windows se almacenan cifradas por usuario en **Windows Credential Manager** respaldado por **DPAPI (`CryptProtectData`)** en `rust-windows/src/vault.rs`:

| Slot / Archivo | Propósito | Acceso desde WebView |
| :--- | :--- | :--- |
| `luixiang/gemini_api` | Dictado Push-to-Talk SMART y Ask AI desde Rust | Solo metadatos (`vault_status`); jamás cruza al WebView. |
| `luixiang/deskdeck_bridge_token` | Token bootstrap / respaldo de emparejamiento de DeskDeck Bridge (USB, Wi-Fi y Bluetooth) | Solo referencia de slot; comparado con `constant_time_eq`. |
| `luixiang/deskdeck_hmac_key` | Clave HMAC-SHA256 de 32 bytes interna para derivar hashes por dispositivo (`paired_devices[].token_hash`) | Slot interno no expuesto al WebView ni a la lista blanca IPC. |
| `%LOCALAPPDATA%\Luixiang\certs\lan-bridge.key.dpapi` | Clave privada del certificado X.509 P-256 para Wi-Fi TLS 1.3 | Nunca expuesta; descifrada solo en memoria Rust para `tokio-rustls`. |

### Controles en `vault.rs` y `ai_service.rs`
- **Captura nativa:** `vault_prompt_store` abre `CredUIPromptForWindowsCredentialsW` fuera del WebView.
- **Consumo en backend y limpieza de memoria:** `read_secret_zeroized` envuelve secretos en `Zeroizing<String>`. Dictado SMART, Ask AI y `vault_verify_gemini` invocan Gemini desde Rust enviando la clave únicamente en el header `x-goog-api-key` (nunca en query string).
- **Redacción defensiva (`redact_google_api_keys`):** antes de truncar o propagar errores HTTP de Gemini hacia la UI, `ai_service.rs` reemplaza cualquier patrón `AIza[A-Za-z0-9_-]+` por `[REDACTED_API_KEY]`.
- **Windows Hello fail-closed y lease de portapapeles:** con `vaultPolicy.requireWindowsHello` activo, las operaciones sin interfaz interactiva (`vault_verify_gemini`, `vault_revoke`) y la desactivación de `requireWindowsHello` o `faceIdHelloConfig.protectClipboard` en `notch_patch_settings` (`apply_settings_patch_with_hello_gate`, serializado con re-verificación bajo el bloqueo de escritura) validan previamente `UserConsentVerifier` en modo estrictamente **fail-closed** (incluyendo `device_not_present` y `not_configured`). **Excepción documentada:** únicamente `vault_prompt_store` conserva fallback interactivo a `CredUIPromptForWindowsCredentialsW` cuando el equipo reporta `device_not_present` o `not_configured` para permitir la captura inicial de credenciales. Asimismo, con `protectClipboard = true`, los comandos IPC `hw_list_clipboard`, `hw_clipboard_set_pinned` y `hw_clipboard_delete` exigen un lease monotónico en backend (`HelloUnlockLease`) concedido por `vault_hello_verify` durante `auto_lock_minutes` y revocado al instante ante expiración, `WTS_SESSION_LOCK` (`Win+L`) o cambios en `protectClipboard` (respondiendo `CLIPBOARD_LOCKED` si está bloqueado). Ante error o cancelación (`VAULT_HELLO_CANCELLED`), el acceso se deniega en Rust y en `src/engine/devices.ts`.

---

## 3. Seguridad del Puente Android (USB, Wi-Fi TLS 1.3 y Bluetooth RFCOMM)

Implementada simétricamente en `rust-windows/src/android_bridge.rs`, `rust-windows/src/bridge_server/` y `app-android/.../data/bridge/BridgeEndpointValidator.kt`:

| Control / Transporte | Comportamiento exacto | Rechazo / Garantía |
| :--- | :--- | :--- |
| **Opt-in estricto** | `enabled = false` por defecto; `0` sockets ni anuncios SDP abiertos. | `BridgeDisabled` |
| **Anti-CSWSH y sin secretos en URL** | HTTP/WS rechaza cualquier header `Origin` y cualquier parámetro `?token=` en URL. Solo acepta `Authorization: Bearer <token>`. | `BrowserOriginBlocked` / `QueryTokenForbidden` |
| **USB (`usb_adb`)** | Loopback exclusivo `127.0.0.1` / `localhost` (`adb reverse tcp:8765 tcp:8765`); no abre puertos de red ni toca el Firewall. | `HostNotAllowed` |
| **Wi-Fi LAN (`wifi_wss`)** | Solo IPs privadas RFC 1918 (`10.*`, `172.16–31.*`, `192.168.*`), `169.254.*` o `*.local`. Exige **TLS 1.3 exclusivo (`wss://` / `TlsVersion.TLS_1_3`)** + pinning **`SHA-256` obligatorio** en `BridgeOkHttpFactory` (fail-closed) con QR efímero (`60 s`, nunca contiene el token) + regla de Firewall **únicamente en perfil `Private`**. Pool global de `32` conexiones con tope de `4` conexiones simultáneas por IP (guardias RAII), timeout de handshake TLS (`5 s`), `header_read_timeout` HTTP/1.1 (`5 s`) y timeout inactivo pre-upgrade (`15 s`) sin afectar sesiones WebSocket ya actualizadas. | `LanRequiresTls` / `QrSessionExpired` / `SecurityException` |
| **Bluetooth Classic RFCOMM (`bluetooth_rfcomm`)** | Socket `AF_BTH` / `BTHPROTO_RFCOMM` + SDP (`94f39d29-7d6d-437d-973b-fba39e49d4ee`) con autenticación y cifrado de enlace obligatorios en el host vía Winsock (**`SO_BTH_AUTHENTICATE`** y **`SO_BTH_ENCRYPT`**, *fail-closed* antes de `bind`/`listen`/`WSASetServiceW`), delimitado NDJSON (máx. `64 KiB`/línea), máx. `4` clientes y primer frame obligatorio `{"type":"auth","token":"..."}` en `≤ 5 s`, identificando al peer por su dirección MAC Bluetooth (`SockAddrBth`) para el limitador de autenticación. Android valida formato MAC en `BridgeEndpointValidator`. | `BRIDGE_BT_SECURITY_ERROR` / `BT_AUTH_TIMEOUT` / `BT_UNAUTHORIZED` / `RATE_LIMITED` |
| **Rate limiting de autenticación por peer (`AuthRateLimiter`)** | Tabla acotada en memoria (máx. `256` peers con expulsión por inactividad de `300 s`) que rastrea fallos consecutivos por IP remota (HTTP/WS) o MAC Bluetooth (RFCOMM). Tras `5` fallos consecutivos aplica backoff exponencial y bloqueo temporal (`2 s` inicial hasta `300 s` máx.), respondiendo HTTP `429 Too Many Requests` con header `Retry-After` o frame RFCOMM `auth_ack` (`ok: false`, `error: "RATE_LIMITED"`). Una autenticación válida reinicia el contador del peer. | `429 RateLimited` (`Retry-After`) / `RATE_LIMITED` |
| **Tokens por dispositivo, comparación constante y cierre inmediato** | Cada dispositivo emparejado recibe un token único (`lxdev_...`) entregado una sola vez en `hello_ack`; Windows persiste únicamente su digest `HMAC-SHA256` (`token_hash`) con clave en `luixiang/deskdeck_hmac_key` (jamás en claro ni expuesto por IPC) y compara todos los digests con `constant_time_eq`. Al revocar un dispositivo (`bridge_revoke_device`), `ActiveSessionRegistry` cierra de inmediato sus sesiones WebSocket (código `4001`, `"device_revoked"`) y Bluetooth RFCOMM (`{"type":"session_revoked"}`) sin reiniciar el listener ni afectar a otros dispositivos, registrando eventos de auditoría zero-payload. En Android el token se cifra **fail-closed** con **Android Keystore (`AES/GCM/NoPadding`, `AKSv1:`)** vía `SecureTokenVault` en `Dispatchers.IO` (sin fallback `PLAIN:`, purgando entradas legadas y con `android:allowBackup="false"` + exclusión explícita de DataStore en `data_extraction_rules.xml` y `backup_rules.xml`). | `Unauthorized` (`401`) / `BT_UNAUTHORIZED` / Close `4001` / `SecureVaultUnavailableException` |
| **Confirmación crítica en Notch** | `system_power` y `process_kill` pasan por la puerta de aprobación del Notch (`120 s`) cuando `require_notch_confirm_for_power_and_kill == true`. | Puerta Notch `120 s` |

Para los pasos operativos de conexión y reglas del Firewall de Windows, consulta [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md).

---

## 4. Seguridad del Servidor MCP 100 % Local y Validación del Host

Implementada en `rust-windows/src/mcp_server.rs`, `rust-windows/src/mcp_runtime/`, `rust-windows/src/command_bus.rs` y `rust-windows/src/ipc/data_cmds.rs`:

1. **Cero puertos TCP y autenticación bidireccional del Named Pipe:** los clientes hablan por `stdio` con `luixiang-mcp.exe` y este con `luixiang.exe` mediante el Named Pipe `\\.\pipe\luixiang-mcp-<USER_SID>`, protegido en el servidor con DACL exclusivo del `USER_SID` (`D:P(A;;GA;;;<USER_SID>)`) y `PIPE_REJECT_REMOTE_CLIENTS`. En el cliente (`luixiang-mcp.exe`), `connect_named_pipe_with_retry` abre siempre el pipe con QoS anónimo (`SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS`) para impedir `ImpersonateNamedPipeClient`, y ejecuta `verify_pipe_server_identity` antes de enviar o leer cualquier byte JSON-RPC: verifica que el propietario del objeto pipe (`GetSecurityInfo`) coincida con `USER_SID`, que el PID servidor (`GetNamedPipeServerProcessId` + `resolve_process_image_path`) corresponda al binario `luixiang.exe` esperado relativo a `luixiang-mcp.exe`, y valida su firma Authenticode offline (`WinVerifyTrust`) siempre que `luixiang-mcp.exe` esté firmado (fallo cerrado inmediato en `--stdio` y `--hook-approve`).
2. **Mínimo privilegio y acoplamiento destructivo:** el servidor inicia apagado y los **13 permisos** comienzan en `false`. `delete_clear_items` está bloqueado (`MCP_PERMISSION_DEPENDENCY_BLOCKED`) si ninguno de los 4 permisos de lectura está activo, y se desactiva en cascada si se apagan todos los de lectura.
3. **Identidad de procesos, verificación del helper y *script runners*:** `inspect_pipe_peer` verifica que `luixiang-mcp.exe` resida en el directorio canónico de instalación de `luixiang.exe` y pase verificación Authenticode (`WinVerifyTrust`) o digest `SHA-256` (`ring`) antes de atribuir el proceso padre; `collect_process_chain` valida marcas de creación (`GetProcessTimes`) en modo *fail-closed* para detener la caminata ante PIDs reciclados. Además inspecciona cada ancestro no-helper de la cadena contra la lista de intérpretes y *script hosts* (`node.exe`, `python.exe`, `python3.exe`, `pythonw.exe`, `py.exe`, `uv.exe`, `pwsh.exe`, `powershell.exe`, `cmd.exe`, `wscript.exe`, `cscript.exe`, `mshta.exe`, `wsl.exe`, `dotnet.exe`, `bash.exe`, `bun.exe`, `deno.exe`), marcando `isScriptRunner = true` con advertencia visible en Notch y DeskDeck. El caché de sesión `AlwaysAllow` (`resolve_always_allow_policy`) exige firma Authenticode válida (`signer_verified == true`), `!isScriptRunner` y herramienta no destructiva (`items_delete` y `shelf_clear` nunca se cachean); los binarios sin firmar o bajo *script runners* siguen operando con aprobación explícita por llamada.
4. **Puerta de aprobación `120 s` y `WTS_SESSION_LOCK`:** las herramientas sensibles esperan aprobación atómica (`agent_resolve_prompt` en Notch o `agent_reply` en Android; el primero que responde cierra ambos con `agent_prompt_resolved`). A los `120 s` expiran (`expired`) y al bloquear Windows (`Win+L`) se cancelan al instante (`locked_out`).
5. **Validación de apertura de objetivos y URLs:** `classify_and_validate_open_target` (`data_cmds.rs`) y `is_allowed_http_url` / `is_blocked_windows_unc_or_device_path` (`mcp_runtime/policies.rs`) bloquean rutas UNC (`\\...`), dispositivos Win32 (`\\.\...`) y esquemas no seguros.
6. **Permisos WebView2 acotados:** `configure_webview2_media_permissions` (`desktop_window.rs`) concede `CAMERA` y `MICROPHONE` en compilaciones *release* exclusivamente a los orígenes empaquetados de Tauri (`http://tauri.localhost`, `https://tauri.localhost`, `tauri://localhost`) y restablece a `COREWEBVIEW2_PERMISSION_STATE_DEFAULT` posibles permisos previos de `http://localhost:3000` y `http://127.0.0.1:3000`; en compilaciones *debug* añade únicamente los orígenes loopback del servidor Vite en el puerto `3000` (`http://localhost:3000`, `http://127.0.0.1:3000`).

---

## 5. Privacidad del Portapapeles y Auditoría Zero-Payload

- **Exclusión de gestores de contraseñas (`CONCEALED_CLIPBOARD_FORMATS`):** tanto `clipboard_history` en SQLite como `read_clipboard` (MCP) y la sincronización con Android descartan entradas marcadas con `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` u `org.nspasteboard.ConcealedType`.
- **Auditoría de `0` bytes (`connection_audit` / `AuditSubTab.tsx`):** persiste únicamente `{ id, timestamp_utc_ms, channel, client_id, action_name, outcome }` (máx. 500 filas FIFO, sin argumentos ni cuerpos de respuesta; `payloadStored: false`). `AuthRejectAuditLimiter` protege **exclusivamente** este registro SQLite coalesciendo ráfagas de `auth_rejected:*` (ventana de `5 s`), de forma independiente a `AuthRateLimiter` (backoff exponencial y bloqueo temporal por peer ante intentos de autenticación fallidos) y a los límites de conexión/timeout del transporte Wi-Fi LAN (`4` conexiones por IP, `header_read_timeout` de `5 s` y timeout inactivo pre-upgrade de `15 s`).

---

## 6. Checklist Rápido de Invariantes de Seguridad

- [ ] Con `android_bridge.enabled = false` y `mcp_server.enabled = false`, no existen sockets en `:8765`, registros SDP Bluetooth ni Named Pipes creados.
- [ ] Cualquier petición HTTP/WS al puente con `Origin` o `?token=` devuelve `403`; en Wi-Fi LAN se exige `wss://` + pinning `SHA-256`; un Bearer inválido responde `401` en tiempo constante.
- [ ] La regla de Firewall para Wi-Fi LAN (`TCP 8765`) aplica únicamente al perfil `Private` (nunca `Public`), verificada con `bridge_firewall_status`.
- [ ] Con `requireWindowsHello = true`, cancelar Windows Hello o carecer de hardware configurado (`device_not_present` / `not_configured`) bloquea `vault_verify_gemini`, `vault_revoke` y el intento de desactivar `requireWindowsHello` o `protectClipboard`; con `protectClipboard = true`, `hw_list_clipboard`, `hw_clipboard_set_pinned` y `hw_clipboard_delete` devuelven `CLIPBOARD_LOCKED` sin un lease activo concedido por `vault_hello_verify`.
- [ ] Ningún token, clave API ni secreto de portapapeles aparece en `config.json`, `luixiang.db`, `localStorage`, QR de 60 s ni `connection_audit`.
