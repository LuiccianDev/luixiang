# ANDROID_CONNECTION_GUIDE.md — Connection and Security Guide (Windows ↔ DeskDeck Android)

Operational guide and single source of truth for connecting **Luixiang Desktop Notch Studio** (Windows 10/11) with **DeskDeck Android** ([`../app-android/`](../app-android/README.md)) over **USB cable (`adb reverse`)**, **encrypted Wi-Fi LAN (WSS / TLS 1.3)**, or **Bluetooth Classic RFCOMM (SPP)**, including **Windows Firewall Private profile** configuration and troubleshooting.

> For the exact JSON message schemas, events, and REST/WS endpoints of protocol v1.2, see [`../app-android/docs/BRIDGE_PROTOCOL.md`](../app-android/docs/BRIDGE_PROTOCOL.md). For the full cryptographic model, see [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md).

---

## 1. Connection Modes and Security

| Aspect | USB (`adb reverse`) | Wi-Fi LAN (`WSS` TLS 1.3) | Bluetooth Classic RFCOMM (SPP) |
| :--- | :--- | :--- | :--- |
| **Address / Identifier** | `127.0.0.1:8765` (loopback) | Local PC IP (e.g., `192.168.1.XXX:8765`) | Paired Bluetooth MAC + UUID `94f39d29-7d6d-437d-973b-fba39e49d4ee` |
| **Protocol** | WebSocket / HTTP over USB tunnel | **TLS 1.3 required:** secure WebSocket (WSS) and HTTPS | `AF_BTH`/`BTHPROTO_RFCOMM` socket + SDP (`NDJSON`, max `64 KiB`/line) |
| **Authentication** | `Authorization: Bearer <token>` header | `Authorization: Bearer <token>` header + **`SHA-256` Certificate Pinning** | First frame `{"type":"auth","token":"..."}` → `auth_ack` within `5 s` (constant-time) |
| **Network configuration** | None (does not touch Firewall) | Home network on **Private** profile + TCP `8765` rule (`Private` only) | Standard Bluetooth pairing in Windows (no Firewall or TCP) |
| **Typical latency** | 1–3 ms | 2–6 ms | Direct link without a router |
| **When to use** | Cable connected, public networks, or quick testing | Daily wireless use at home or office | No Wi-Fi or networks with client isolation (*AP Isolation*) |

### Why a direct local connection instead of a cloud server?
The bridge operates 100% inside your local network (like KDE Connect, LocalSend, or Stream Deck Mobile) for three reasons:
1. **Minimal latency (2–5 ms):** volume controls, lyrics, deck buttons, and agent approvals respond immediately.
2. **Privacy and zero cost:** no traffic leaves to the Internet and there is no dependency on external servers or subscriptions.
3. **Real isolation:** the Firewall rule applies exclusively to networks marked as **Private**; if you connect your laptop to a café or public network, Windows automatically blocks port `8765`.

---

## 2. Windows Network and Firewall Setup (Wi-Fi LAN Only)

By default, Windows classifies new Wi-Fi networks as **Public** and blocks incoming connections on port `8765`. This causes `Connect timeout (3000 ms)` errors on the phone even when the QR code scanned successfully.

> **Important:** These changes only allow local traffic inside your home Wi-Fi (**Private profile**) to TCP port `8765`. They do not open ports to the Internet or allow access on Public networks (`bridge_firewall_status` in Rust verifies that the rule does not expose the `Public` profile).

### Option A — Quick PowerShell Setup (Administrator)
Open **Windows PowerShell as Administrator** (right-click Start → *Terminal (Administrator)*) and run:

```powershell
# 1. Set your current Wi-Fi network profile to Private
Get-NetConnectionProfile | Set-NetConnectionProfile -NetworkCategory Private

# 2. Allow TCP port 8765 on Private networks only
netsh advfirewall firewall add rule name="Luixiang Android Bridge (LAN Privada TLS)" dir=in action=allow protocol=TCP localport=8765 profile=private
```

You should see `Ok.`.

### Option B — Manual GUI Setup (no terminal)
1. **Set your Wi-Fi to Private:**
   - Open **Windows Settings** (`Win + I`) → **Network & internet** → **Wi-Fi** → click your connected network name.
   - Under **Network profile type**, switch from **Public** to **Private**.
2. **Create the inbound Firewall rule:**
   - Press `Win + R`, type `wf.msc`, and press **Enter** (*Windows Defender Firewall with Advanced Security*).
   - Select **Inbound Rules** (left pane) → **New Rule...** (right pane).
   - Choose **Port** → **Next** → **TCP**, select **Specific local ports**, and enter `8765` → **Next**.
   - Keep **Allow the connection** → **Next**.
   - Check **Private** only (uncheck *Domain* and *Public*) → **Next**.
   - Name the rule `Luixiang Android Bridge (LAN Privada TLS)` → **Finish**.

### Development Mode (`npm run dev:desktop` and `cargo test`): hidden block rules and cleanup

During local development, each build in `rust-windows\target\debug\` (`luixiang.exe` and temporary test binaries `luixiang_desktop_notch-<hash>.exe`) is unsigned. If the Windows Defender Firewall prompt is ever dismissed or cancelled, Windows creates per-executable **`Action = Block`** rules that **take precedence over the port `8765` allow rule**.

1. **Inspect existing rules (standard PowerShell):**
   ```powershell
   Get-NetFirewallApplicationFilter | Where-Object { $_.Program -like "*luixiang*" } | Get-NetFirewallRule | Select-Object DisplayName, Direction, Action, Enabled, Profile
   ```
2. **Remove accumulated block rules and allow the debug binary on the Private profile only (PowerShell as Administrator):**
   ```powershell
   Get-NetFirewallApplicationFilter | Where-Object { $_.Program -like "*luixiang*" } | Get-NetFirewallRule | Where-Object { $_.Action -eq "Block" } | Remove-NetFirewallRule
   New-NetFirewallRule -DisplayName "Luixiang Studio (Debug LAN)" -Direction Inbound -Action Allow -Program "<REPO_PATH>\rust-windows\target\debug\luixiang.exe" -Profile Private
   ```
3. **Clean up Firewall rules when done developing or moving to the production installer (PowerShell as Administrator):**
   ```powershell
   Remove-NetFirewallRule -DisplayName "Luixiang Studio (Debug LAN)", "Luixiang Android Bridge (LAN Privada TLS)" -ErrorAction SilentlyContinue
   ```

> **Note for end users and production installers (MSI / NSIS):** End users do not need to run PowerShell commands. In production distribution builds (`npm run build:installer`), the Private-profile rule for the installed `luixiang.exe` is managed by the MSI installer and removed on uninstall (see `docs/PACKAGING_AND_RELEASE.md`).

---

## 3. Step-by-Step: Wi-Fi LAN Connection (WSS + QR)

1. **On Windows (`Luixiang Desktop Notch Studio`):**
   - Open **Settings › Connections › Android Bridge**.
   - Enable the bridge (**Enable Android Bridge**) and select the **Wi-Fi (LAN)** transport.
   - Verify that the **ephemeral QR code (60 s)** displays the local IP assigned by your router (format `192.168.1.XXX:8765`, where `XXX` is your PC's last octet).
   - *(Security)* The QR includes the local IP, port, and TLS `SHA-256` certificate fingerprint; **it never includes the plaintext Bearer token**.
2. **On Android (`DeskDeck PC Bridge`):**
   - Open connection settings and select the **Wi-Fi / Local LAN** tab.
   - Scan the QR code shown on Windows (or confirm the IP, port `8765`, and `SHA-256` fingerprint).
   - Ensure the **Bearer Auth Token** matches the token stored in Windows Vault.
   - Tap **Test Ping**, then **Save & Connect**.

---

## 4. Step-by-Step: USB Cable Connection (`adb reverse`, no Firewall)

Useful if you prefer not to open the Firewall or are on a network with router client isolation:

1. Connect the phone via USB cable with **USB Debugging** enabled.
2. On Windows (`Luixiang Desktop › Settings › Connections › Android Bridge`), select the **USB (ADB)** transport.
3. From the repository root (no Administrator privileges required), create the reverse tunnel:
   ```powershell
   npm run android:adb-reverse
   ```
   *(Internally runs `adb reverse tcp:8765 tcp:8765`, auto-detecting `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe` if `adb` is not in `PATH`.)*
4. In **DeskDeck Android**, select the **USB (ADB Reverse)** tab, confirm it points to `127.0.0.1:8765`, and tap **Test Ping** or **Save & Connect**.

---

## 4.1 Step-by-Step: Bluetooth Classic RFCOMM Connection (no Wi-Fi or Firewall)

Useful when you do not share a Wi-Fi network with the PC or the router enforces *AP Isolation*:

1. **Pair the phone and PC in Windows** (*Settings → Bluetooth & devices*).
2. **On Windows (`Luixiang Desktop › Settings › Connections › Android Bridge`):**
   - Select the **Bluetooth RFCOMM** transport and turn on **Enable Android Bridge**.
   - The native server (`rust-windows/src/bridge_server/bt_rfcomm.rs`) binds `AF_BTH` / `BTHPROTO_RFCOMM` and advertises the SDP service **`Luixiang DeskDeck Bridge v1.2`** (UUID `94f39d29-7d6d-437d-973b-fba39e49d4ee`, max 4 concurrent clients).
3. **On Android (`DeskDeck PC Bridge`):**
   - Select **Bluetooth (RFCOMM)** and grant the `BLUETOOTH_CONNECT` permission (Android 12+).
   - Choose your paired PC (or enter its MAC address `AA:BB:CC:DD:EE:FF`).
   - Enter the same **Bearer Auth Token** from Windows and tap **Save & Connect**.
   - The client sends `{"type":"auth","token":"..."}` as the first NDJSON frame (`5 s` timeout), validates `auth_ack`, sends `hello` v1.2, and maintains a `{"type":"ping"}` ↔ `{"type":"pong"}` heartbeat every `15 s`.

---

## 5. Wi-Fi 2.4 GHz vs. 5 GHz and Troubleshooting

### Does it matter if the PC is on 2.4 GHz and the phone is on 5 GHz?
- **Usually not:** on most home routers, `2.4G` and `5G` share the same subnet (e.g., `192.168.1.XXX`, RFC 1918 private range) and can reach each other.
- **Exception (*AP Isolation* / Client Isolation):** some routers isolate clients across bands or block direct Wi-Fi peer-to-peer traffic.
- **How to check in 2 seconds:** run `ping` from your PC to the phone's IP (no admin privileges required):
  ```powershell
  ping -n 2 <PHONE_IP>
  ```
  - If it replies (`time=4ms`, `0% loss`), both devices can reach each other over the LAN.
  - If it reports a timeout or unreachable host, connect both devices to the **same band** (ideally `5G` for lower latency) or disable *AP Isolation* on the router.

### Quick Troubleshooting Table

| Error in DeskDeck Android | Most Likely Cause | Solution |
| :--- | :--- | :--- |
| `Connect timeout has expired (3000 ms)` on `/api/health` (port `8765`) | Windows Firewall blocking port `8765`, hidden `Block` rule on `luixiang.exe`, network set to **Public**, or *AP Isolation* on the router. | Apply Section 2 (Private profile + TCP `8765` rule + clean up `Block` rules in dev mode) and verify `ping` between PC and phone. |
| Studio shows `Off · No open ports` even though the toggle is on | When restarting `npm run dev:desktop` with `auto_start_with_notch` disabled, port `8765` is not opened automatically and the visible QR is preview-only. | Toggle **Enable Android Bridge** off and back on (or enable *Auto-start with Notch*), confirm green status on `192.168.1.XXX:8765`, and scan the new QR. |
| `Failed to connect to /127.0.0.1:8765` | Android is on the **USB (ADB Reverse)** tab without an active tunnel, or the PC is in Wi-Fi mode. | Switch to the **Wi-Fi / Local LAN** tab for Wi-Fi, or run `adb reverse tcp:8765 tcp:8765` for USB. |
| `401 Unauthorized` | The Bearer token on Android does not match the one stored on Windows (the QR never includes the token). | Update the token in **Settings › Connections › Android Bridge** (Windows) and in **Bearer Auth Token** (Android). |
| TLS certificate error / Pinning mismatch | The QR expired (60 s) or the local certificate on Windows was rotated. | Generate a new QR on Windows and scan it again from DeskDeck Android. |
| `INVALID_PAYLOAD` when switching transport | Contract mismatch between UI and backend (fixed in `rust-windows`). | Restart `Luixiang Desktop` with the updated build (`usb_adb` / `wifi_wss` / `bluetooth_rfcomm`). |

---

### Android Client Security (DeskDeck)

The mobile client enforces three local invariants without depending on external servers:

- **Fail-closed vault (`SecureTokenVault`):** the Bearer token is encrypted exclusively with **Android Keystore (`AES/GCM/NoPadding`, prefix `AKSv1:`)**. If Keystore is unavailable, `SecureVaultUnavailableException` is thrown and it never falls back to plaintext or Base64 (`PLAIN:`); any legacy `PLAIN:` entry found on disk is discarded and purged.
- **No cloud backups or transfers:** `AndroidManifest.xml` sets `android:allowBackup="false"`, and `data_extraction_rules.xml` / `backup_rules.xml` explicitly exclude `datastore/deskdeck_secure_vault.preferences_pb` and `datastore/deskdeck_prefs.preferences_pb`.
- **TLS 1.3 only and mandatory pinning on Wi-Fi LAN:** `BridgeOkHttpFactory` restricts `WIFI_LAN` connections to `TlsVersion.TLS_1_3` only and requires a valid `SHA-256` pin (fails with `SecurityException` if missing).

---

## 6. Quick 1-Minute Verification Checklist

- [ ] `Luixiang Desktop` is running and the **Android Bridge** is enabled on the chosen transport (`USB`, `Wi-Fi LAN`, or `Bluetooth RFCOMM`).
- [ ] On Wi-Fi: the Windows network is on the **Private** profile, the rule `Luixiang Android Bridge (LAN Privada TLS)` exists for TCP `8765`, and `ping -n 2 <PHONE_IP>` replies with `0% loss`.
- [ ] On USB: `npm run android:adb-reverse` completed without errors.
- [ ] On Bluetooth RFCOMM: the phone and PC are paired in Windows and `BLUETOOTH_CONNECT` is granted on Android.
- [ ] On DeskDeck Android, the matching tab is selected with the same **Bearer Auth Token** and the session stays active.
