# ANDROID_CONNECTION_GUIDE.md — Guía de Conexión y Seguridad (Windows ↔ DeskDeck Android)

Guía operativa y fuente única del proyecto para conectar **Luixiang Desktop Notch Studio** (Windows 10/11) con **DeskDeck Android** ([`../app-android/`](../app-android/README.md)) por **cable USB (`adb reverse`)**, **Wi-Fi LAN cifrado (WSS / TLS 1.3)** o **Bluetooth Classic RFCOMM (SPP)**, incluyendo la configuración del **Firewall de Windows en perfil Privado** y el diagnóstico de errores.

> Para el esquema exacto de mensajes JSON, eventos y endpoints REST/WS del protocolo v1.2, consulta [`../app-android/docs/BRIDGE_PROTOCOL.md`](../app-android/docs/BRIDGE_PROTOCOL.md). Para el modelo criptográfico completo, consulta [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md).

---

## 1. Modos de Conexión y Seguridad

| Aspecto | USB (`adb reverse`) | Wi-Fi LAN (`WSS` TLS 1.3) | Bluetooth Classic RFCOMM (SPP) |
| :--- | :--- | :--- | :--- |
| **Dirección / Identificador** | `127.0.0.1:8765` (loopback) | IP local de tu PC (ej. `192.168.1.XXX:8765`) | MAC Bluetooth emparejada + UUID `94f39d29-7d6d-437d-973b-fba39e49d4ee` |
| **Protocolo** | WebSocket / HTTP sobre túnel USB | **Obligatorio TLS 1.3:** WebSocket seguro (WSS) y HTTPS | Socket `AF_BTH`/`BTHPROTO_RFCOMM` + SDP (`NDJSON` máx. `64 KiB`/línea) |
| **Autenticación** | Header `Authorization: Bearer <token>` | Header `Authorization: Bearer <token>` + **Certificate Pinning `SHA-256`** | Primer frame `{"type":"auth","token":"..."}` → `auth_ack` en `5 s` (constante) |
| **Configuración de red** | Ninguna (no toca el Firewall) | Red doméstica en perfil **Privado** + regla TCP `8765` (solo `Private`) | Emparejamiento Bluetooth estándar en Windows (no usa Firewall ni TCP) |
| **Latencia típica** | 1–3 ms | 2–6 ms | Enlace directo sin router |
| **Cuándo usarlo** | Cable conectado, redes públicas o pruebas rápidas | Uso diario inalámbrico en casa u oficina | Sin Wi-Fi o en redes con aislamiento de clientes (*AP Isolation*) |

### ¿Por qué conexión local directa y no un servidor en la nube?
El puente funciona 100 % dentro de tu red local (igual que KDE Connect, LocalSend o Stream Deck Mobile) por tres razones:
1. **Latencia mínima (2–5 ms):** el control de volumen, letras, botones del deck y aprobaciones de agentes responde al instante.
2. **Privacidad y cero costos:** ningún tráfico sale a Internet ni depende de servidores externos o suscripciones.
3. **Aislamiento real:** la regla del Firewall aplica exclusivamente a redes marcadas como **Privadas**; si conectas la laptop en un café o red pública, Windows bloquea el puerto `8765` automáticamente.

---

## 2. Preparación de Red y Firewall en Windows (Solo para Wi-Fi LAN)

Por defecto, Windows suele clasificar redes Wi-Fi nuevas como **Públicas** y bloquea conexiones entrantes en el puerto `8765`. Esto provoca errores de `Connect timeout (3000 ms)` en el teléfono aunque el código QR se haya escaneado bien.

> **Importante:** Estos cambios solo permiten tráfico local dentro de tu Wi-Fi doméstica (**perfil Privado**) hacia el puerto TCP `8765`. No abren puertos hacia Internet ni permiten acceso en redes Públicas (`bridge_firewall_status` en Rust verifica que la regla no exponga el perfil `Public`).

### Opción A — Rápida por PowerShell (Administrador)
Abre **Windows PowerShell como Administrador** (clic derecho en Inicio → *Terminal (Administrador)*) y ejecuta:

```powershell
# 1. Marcar tu red Wi-Fi actual como Privada
Get-NetConnectionProfile | Set-NetConnectionProfile -NetworkCategory Private

# 2. Permitir el puerto TCP 8765 únicamente en redes Privadas
netsh advfirewall firewall add rule name="Luixiang Android Bridge (LAN Privada TLS)" dir=in action=allow protocol=TCP localport=8765 profile=private
```

Deberías ver `Aceptar` (u `Ok.`).

### Opción B — Manual desde la interfaz gráfica (sin consola)
1. **Cambiar tu Wi-Fi a Privada:**
   - Abre **Configuración de Windows** (`Win + I`) → **Red e Internet** → **Wi-Fi** → haz clic en el nombre de tu red conectada.
   - En **Tipo de perfil de red**, cambia de **Pública** a **Privada**.
2. **Crear la regla de entrada en el Firewall:**
   - Presiona `Win + R`, escribe `wf.msc` y pulsa **Enter** (*Windows Defender Firewall con seguridad avanzada*).
   - Selecciona **Reglas de entrada** (panel izquierdo) → **Nueva regla...** (panel derecho).
   - Elige **Puerto** → **Siguiente** → **TCP**, marca **Puertos locales específicos** y escribe `8765` → **Siguiente**.
   - Deja **Permitir la conexión** → **Siguiente**.
   - Marca únicamente **Privado** (desmarca *Dominio* y *Público*) → **Siguiente**.
   - Asigna el nombre `Luixiang Android Bridge (LAN Privada TLS)` → **Finalizar**.

### Modo Desarrollo (`npm run dev:desktop` y `cargo test`): bloqueos ocultos y limpieza

Durante el desarrollo local, cada compilación en `rust-windows\target\debug\` (`luixiang.exe` y binarios temporales de prueba `luixiang_desktop_notch-<hash>.exe`) carece de firma de instalador. Si alguna vez se cierra o cancela el aviso de Windows Defender Firewall, Windows crea reglas **`Action = Block`** por ejecutable que **tienen prioridad sobre la regla del puerto `8765`**.

1. **Inspeccionar reglas existentes (PowerShell normal):**
   ```powershell
   Get-NetFirewallApplicationFilter | Where-Object { $_.Program -like "*luixiang*" } | Get-NetFirewallRule | Select-Object DisplayName, Direction, Action, Enabled, Profile
   ```
2. **Eliminar bloqueos acumulados y permitir el binario de desarrollo solo en perfil Privado (PowerShell como Administrador):**
   ```powershell
   Get-NetFirewallApplicationFilter | Where-Object { $_.Program -like "*luixiang*" } | Get-NetFirewallRule | Where-Object { $_.Action -eq "Block" } | Remove-NetFirewallRule
   New-NetFirewallRule -DisplayName "Luixiang Studio (Debug LAN)" -Direction Inbound -Action Allow -Program "<RUTA_REPO>\rust-windows\target\debug\luixiang.exe" -Profile Private
   ```
3. **Limpiar el Firewall al terminar el desarrollo o pasar al instalador de producción (PowerShell como Administrador):**
   ```powershell
   Remove-NetFirewallRule -DisplayName "Luixiang Studio (Debug LAN)", "Luixiang Android Bridge (LAN Privada TLS)" -ErrorAction SilentlyContinue
   ```

> **Nota para usuarios finales e instaladores de producción (MSI / NSIS):** El usuario final no debe ejecutar comandos de PowerShell. En las compilaciones finales de distribución (`npm run build:installer`), la regla de perfil Privado para el `luixiang.exe` instalado se integra en el instalador y se elimina al desinstalar (ver `docs/PACKAGING_AND_RELEASE.md`).

---

## 3. Paso a Paso: Conexión por Wi-Fi LAN (WSS + QR)

1. **En Windows (`Luixiang Desktop Notch Studio`):**
   - Abre **Configuración › Conexiones › Puente Android**.
   - Activa el puente (**Habilitar Puente Android**) y selecciona el transporte **Wi-Fi (LAN)**.
   - Verifica que aparezca el **código QR efímero (60 s)** con la IP local de ejemplo/asignada por tu router (formato `192.168.1.XXX:8765`, donde `XXX` es el último octeto de tu PC).
   - *(Seguridad)* El QR incluye la IP local, el puerto y la huella TLS `SHA-256` del certificado; **nunca incluye el Bearer token en texto plano**.
2. **En Android (`DeskDeck PC Bridge`):**
   - Abre los ajustes de conexión y selecciona la pestaña **Wi-Fi / Local LAN**.
   - Escanea el código QR mostrado en Windows (o confirma la IP, puerto `8765` y huella `SHA-256`).
   - Asegúrate de que el **Bearer Auth Token** coincida con el token guardado en la Bóveda de Windows.
   - Toca **Test Ping** y luego **Save & Connect**.

---

## 4. Paso a Paso: Conexión por Cable USB (`adb reverse`, sin Firewall)

Útil si prefieres no abrir el Firewall o estás en una red donde el router aísla dispositivos:

1. Conecta el teléfono por cable USB con **Depuración USB** activada.
2. En Windows (`Luixiang Desktop › Configuración › Conexiones › Puente Android`), selecciona el transporte **USB (ADB)**.
3. Desde la raíz del proyecto (no requiere Administrador), crea el túnel inverso:
   ```powershell
   npm run android:adb-reverse
   ```
   *(Internamente ejecuta `adb reverse tcp:8765 tcp:8765` auto-detectando `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe` si `adb` no está en `PATH`).*
4. En **DeskDeck Android**, selecciona la pestaña **USB (ADB Reverse)**, verifica que apunte a `127.0.0.1:8765` y toca **Test Ping** o **Save & Connect**.

---

## 4.1 Paso a Paso: Conexión por Bluetooth Classic RFCOMM (sin Wi-Fi ni Firewall)

Útil cuando no compartes red Wi-Fi con el PC o el router aplica *AP Isolation*:

1. **Empareja el teléfono y el PC en Windows** (*Configuración → Bluetooth y dispositivos*).
2. **En Windows (`Luixiang Desktop › Configuración › Conexiones › Puente Android`):**
   - Selecciona el transporte **Bluetooth RFCOMM** y enciende **Habilitar Puente Android**.
   - El servidor nativo (`rust-windows/src/bridge_server/bt_rfcomm.rs`) enlaza `AF_BTH` / `BTHPROTO_RFCOMM` y publica el servicio SDP **`Luixiang DeskDeck Bridge v1.2`** (UUID `94f39d29-7d6d-437d-973b-fba39e49d4ee`, máx. 4 clientes simultáneos).
3. **En Android (`DeskDeck PC Bridge`):**
   - Selecciona **Bluetooth (RFCOMM)** y concede el permiso `BLUETOOTH_CONNECT` (Android 12+).
   - Elige tu PC emparejado (o ingresa su dirección MAC `AA:BB:CC:DD:EE:FF`).
   - Introduce el mismo **Bearer Auth Token** de Windows y pulsa **Save & Connect**.
   - El cliente envía `{"type":"auth","token":"..."}` como primer frame NDJSON (tiempo límite `5 s`), valida `auth_ack`, inicia `hello` v1.2 y mantiene heartbeat `{"type":"ping"}` ↔ `{"type":"pong"}` cada `15 s`.

---

## 5. Wi-Fi 2.4 GHz vs. 5 GHz y Diagnóstico de Errores

### ¿Importa si la PC está en 2.4 GHz y el teléfono en 5 GHz?
- **Normalmente no:** en la mayoría de routers domésticos, las redes `2.4G` y `5G` comparten la misma subred (por ejemplo `192.168.1.XXX`, rango privado RFC 1918) y pueden comunicarse entre sí.
- **Excepción (*AP Isolation* / Aislamiento de clientes):** algunos routers separan los clientes entre bandas o impiden la comunicación directa entre equipos Wi-Fi.
- **Cómo verificarlo en 2 segundos:** corre un `ping` desde tu PC hacia la IP del teléfono (sin permisos de administrador):
  ```powershell
  ping -n 2 <IP_DEL_TELEFONO>
  ```
  - Si responde (`tiempo=4ms`, `0% perdidos`), ambos equipos se ven perfectamente en la LAN.
  - Si da `Tiempo de espera agotado` o `Host de destino inaccesible`, conecta ambos dispositivos a la **misma banda** (idealmente `5G` por menor latencia) o desactiva *AP Isolation* en el router.

### Tabla de Solución Rápida de Errores

| Error en DeskDeck Android | Causa más probable | Solución |
| :--- | :--- | :--- |
| `Connect timeout has expired (3000 ms)` en `/api/health` (puerto `8765`) | Firewall de Windows bloqueando el puerto `8765`, regla `Block` oculta sobre `luixiang.exe`, red marcada como **Pública**, o *AP Isolation* en el router. | Aplica la Sección 2 (perfil Privado + regla TCP `8765` + limpieza de reglas `Block` en modo desarrollo) y comprueba `ping` entre PC y teléfono. |
| En Studio aparece `Off · No open ports` aunque el interruptor esté encendido | Al reiniciar `npm run dev:desktop` con `auto_start_with_notch` desactivado, el puerto `8765` no se abre automáticamente y el QR visible es solo de vista previa. | Apaga y vuelve a encender **Habilitar Puente Android** (o activa *Auto-start with Notch*), confirma el estado verde en `192.168.1.XXX:8765` y escanea el nuevo QR. |
| `Failed to connect to /127.0.0.1:8765` | La app Android está en la pestaña **USB (ADB Reverse)** sin túnel activo, o la PC está en modo Wi-Fi. | Cambia a la pestaña **Wi-Fi / Local LAN** si usas Wi-Fi, o ejecuta `adb reverse tcp:8765 tcp:8765` si usas USB. |
| `401 Unauthorized` | El Bearer token en Android no coincide con el almacenado en Windows (recuerda que el QR nunca incluye el token). | Actualiza el token en **Configuración › Conexiones › Puente Android** (Windows) y en **Bearer Auth Token** (Android). |
| Error de certificado TLS / Pinning mismatch | El QR expiró (60 s) o se rotó el certificado local en Windows. | Genera un nuevo QR en Windows y vuelve a escanearlo desde DeskDeck Android. |
| `INVALID_PAYLOAD` al cambiar transporte | Desajuste de contrato entre UI y backend (corregido en `rust-windows`). | Reinicia `Luixiang Desktop` en su compilación actualizada (`usb_adb` / `wifi_wss` / `bluetooth_rfcomm`). |

---

### Seguridad en el cliente Android (DeskDeck)

El cliente móvil refuerza tres invariantes locales sin depender de servidores externos:

- **Bóveda fail-closed (`SecureTokenVault`):** el Bearer token se cifra exclusivamente con **Android Keystore (`AES/GCM/NoPadding`, prefijo `AKSv1:`)**. Si el Keystore no está disponible, se lanza `SecureVaultUnavailableException` y nunca se degrada a texto plano ni Base64 (`PLAIN:`); cualquier entrada legada `PLAIN:` encontrada en disco se descarta y se purga.
- **Sin copias en la nube ni transferencias:** `AndroidManifest.xml` fija `android:allowBackup="false"`, y `data_extraction_rules.xml` / `backup_rules.xml` excluyen explícitamente `datastore/deskdeck_secure_vault.preferences_pb` y `datastore/deskdeck_prefs.preferences_pb`.
- **TLS 1.3 exclusivo y pinning obligatorio en Wi-Fi LAN:** `BridgeOkHttpFactory` restringe las conexiones `WIFI_LAN` únicamente a `TlsVersion.TLS_1_3` y exige un pin `SHA-256` válido (falla con `SecurityException` si falta).

---

## 6. Checklist Rápido de Verificación (1 Minuto)

- [ ] `Luixiang Desktop` está abierto y el **Puente Android** está encendido en el transporte elegido (`USB`, `Wi-Fi LAN` o `Bluetooth RFCOMM`).
- [ ] En modo Wi-Fi: la red de Windows está en perfil **Privado**, existe la regla `Luixiang Android Bridge (LAN Privada TLS)` para TCP `8765` y `ping -n 2 <IP_DEL_TELEFONO>` responde con `0% perdidos`.
- [ ] En modo USB: `npm run android:adb-reverse` terminó sin errores.
- [ ] En modo Bluetooth RFCOMM: el teléfono y el PC están emparejados en Windows y el permiso `BLUETOOTH_CONNECT` está concedido en Android.
- [ ] En DeskDeck Android está seleccionada la pestaña correspondiente con el mismo **Bearer Auth Token** y la sesión queda activa.
