; Extra steps for the Tauri NSIS installer.
; The installer itself already offers "Just me" (no admin) or "All users" (admin),
; creates the Start menu entry, and offers a desktop shortcut on the finish page.

!macro NSIS_HOOK_PREINSTALL
  ; Up to 0.1.2 the publisher was "github" (Tauri takes it from the app id), and
  ; the installer remembers its folder under the publisher's name. On an update,
  ; use the folder from the old entry, or a Mooring in a folder someone chose
  ; would be installed a second time in the default one. Then drop that entry.
  !define OLDPRODUCTKEY "Software\github\${PRODUCTNAME}"
  ReadRegStr $R0 SHCTX "${OLDPRODUCTKEY}" ""
  ReadRegStr $R1 SHCTX "${MANUPRODUCTKEY}" ""
  ${If} $R0 != ""
  ${AndIf} $R1 == ""
  ${AndIf} $CmdLineInstallDir == ""
    ${If} $PassiveMode = 1
    ${OrIf} $UpdateMode = 1
    ${OrIf} ${Silent}
      StrCpy $INSTDIR $R0
      SetOutPath $INSTDIR
    ${EndIf}
  ${EndIf}
  ${If} $R0 != ""
    DeleteRegKey SHCTX "${OLDPRODUCTKEY}"
    ; Only if empty: GitHub's own apps may use this key too.
    DeleteRegKey /ifempty SHCTX "Software\github"
  ${EndIf}
  !undef OLDPRODUCTKEY
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Mooring turns on "run at startup" for each user the first time it runs.
  ; Remove that entry for the uninstalling user so nothing is left behind.
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Mooring"
!macroend
