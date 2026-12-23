; NSIS installer hooks for Luixiang Notch
;
; Creates the inbound TCP 8765 Private-profile Firewall rule bound to
; "$INSTDIR\luixiang.exe" when the installer runs with sufficient privileges,
; and removes it on uninstall. Standard non-admin `currentUser` installs skip
; the netsh calls silently without failing installation or touching user data
; in %APPDATA%\Luixiang\, %LOCALAPPDATA%\Luixiang\, or Credential Manager.

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="Luixiang Android Bridge (LAN Privada TLS)"'
  Pop $0
  nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall add rule name="Luixiang Android Bridge (LAN Privada TLS)" dir=in action=allow program="$INSTDIR\luixiang.exe" protocol=TCP localport=8765 profile=private enable=yes'
  Pop $0
  Pop $0
  ClearErrors
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Push $0
  nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="Luixiang Android Bridge (LAN Privada TLS)"'
  Pop $0
  Pop $0
  ClearErrors
!macroend
