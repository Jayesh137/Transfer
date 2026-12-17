; Firewall rule for Transfer (PRD S4): Private + Public profiles, local subnet only.
; Windows often classes networks away from home as "Public", so Private alone isn't enough.

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec 'netsh advfirewall firewall delete rule name="Transfer"'
  nsExec::Exec 'netsh advfirewall firewall add rule name="Transfer" dir=in action=allow program="$INSTDIR\${MAINBINARYNAME}.exe" enable=yes profile=private,public remoteip=localsubnet'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  nsExec::Exec 'netsh advfirewall firewall delete rule name="Transfer"'
!macroend
