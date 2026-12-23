; NSIS installer hooks for Luixiang Notch
;
; Note: While installMode is `currentUser` (defaulting $INSTDIR to %LOCALAPPDATA%),
; creating a machine-wide inbound Firewall allow rule for a user-writable binary
; is intentionally omitted (SEC-L7). Automatic Firewall rule provisioning is
; reserved for per-machine MSI installs under admin-protected Program Files.
; User data in %APPDATA%\Luixiang\, %LOCALAPPDATA%\Luixiang\, and Credential Manager
; is preserved on uninstall.

!macro NSIS_HOOK_POSTINSTALL
  ClearErrors
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Push $0
  nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="Luixiang Android Bridge (LAN Privada TLS)"'
  Pop $0
  Pop $0
  ClearErrors
!macroend
