; Releases before 0.2.0 installed per user. Remove that copy so the machine
; does not end up with two installs and two Start menu entries.
; Settings and the queue live in %APPDATA% and are kept.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R8 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}" "UninstallString"
  ${If} $R8 != ""
    ExecWait '$R8 /S'
  ${EndIf}
!macroend
