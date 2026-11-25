; Tauri NSIS hooks (bundle.windows.nsis.installerHooks in tauri.conf.json).

; Uninstalling while Glint runs closes it without its usual cleanup, which
; would leave the Windows taskbar hidden with no Glint left to restore it.
; Glint's --restore-taskbar puts it back from the marker and exits at once.
!macro NSIS_HOOK_PREUNINSTALL
  IfFileExists "$INSTDIR\${MAINBINARYNAME}.exe" 0 +2
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --restore-taskbar'
!macroend
