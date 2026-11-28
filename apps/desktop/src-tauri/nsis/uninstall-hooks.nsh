; Hooks de desinstalação do Vibe Coding Auditor.
;
; A remoção padrão do Tauri apaga %APPDATA%\<identifier> quando a opção
; "Delete app data" está marcada. Este arquivo acrescenta a confirmação
; explícita e a remoção dos auditor.toml somente das raízes que o aplicativo
; registrou em registered-projects.txt. Nenhuma varredura do disco é feita.

Var VcaHandle
Var VcaLine
Var VcaLast
Var VcaMessage
Var VcaCount
Var VcaDeleteFlag

Function un.VcaTrimLine
  ; FileRead devolve a quebra de linha no final; o manifesto é gravado com LF.
  StrCpy $VcaLast $VcaLine 1 -1
  ${If} $VcaLast == "$\n"
    StrCpy $VcaLine $VcaLine -1
    StrCpy $VcaLast $VcaLine 1 -1
    ${If} $VcaLast == "$\r"
      StrCpy $VcaLine $VcaLine -1
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.VcaBuildDataDeletionMessage
  StrCpy $VcaMessage "Deseja apagar o banco de histórico e os dados locais do Vibe Coding Auditor?$\r$\n$\r$\nSomente os contratos dos projetos registrados pelo aplicativo serão removidos:"
  StrCpy $VcaCount 0
  FileOpen $VcaHandle "$APPDATA\com.vibecodingauditor.desktop\registered-projects.txt" r
  IfErrors vca_message_done

vca_message_loop:
  FileRead $VcaHandle $VcaLine
  IfErrors vca_message_done
  Call un.VcaTrimLine
  ${If} $VcaLine != ""
    StrCpy $VcaMessage "$VcaMessage$\r$\n- $VcaLine\auditor.toml"
    IntOp $VcaCount $VcaCount + 1
  ${EndIf}
  Goto vca_message_loop

vca_message_done:
  ${If} $VcaCount = 0
    StrCpy $VcaMessage "$VcaMessage$\r$\nNenhum projeto registrado encontrado; nenhum auditor.toml será removido."
  ${EndIf}
  FileClose $VcaHandle
FunctionEnd

Function un.VcaDeleteRegisteredContracts
  FileOpen $VcaHandle "$APPDATA\com.vibecodingauditor.desktop\registered-projects.txt" r
  IfErrors vca_delete_done

vca_delete_loop:
  FileRead $VcaHandle $VcaLine
  IfErrors vca_delete_done
  Call un.VcaTrimLine
  ${If} $VcaLine != ""
    Delete "$VcaLine\auditor.toml"
  ${EndIf}
  Goto vca_delete_loop

vca_delete_done:
  FileClose $VcaHandle
FunctionEnd

!macro NSIS_HOOK_PREUNINSTALL
  ; O diretório de dados desta instalação é por usuário, como no instalador.
  SetShellVarContext current

  ; O template do Tauri não oferece /DELETEAPPDATA no instalador desta versão;
  ; o hook aceita a opção explicitamente como confirmação não interativa.
  ClearErrors
  ${GetOptions} $CMDLINE "/DELETEAPPDATA" $VcaDeleteFlag
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}

  ; Atualizações preservam dados. Sem interação, só /DELETEAPPDATA autoriza.
  ${If} $UpdateMode <> 1
    ${If} $DeleteAppDataCheckboxState = 1
      Call un.VcaDeleteRegisteredContracts
    ${ElseIf} ${Silent}
      ; Sem confirmação explícita, preserva os dados.
    ${ElseIf} $PassiveMode = 1
      ; Sem interação não há confirmação: preserva os dados.
    ${Else}
      Call un.VcaBuildDataDeletionMessage
      MessageBox MB_ICONQUESTION|MB_YESNO|MB_DEFBUTTON2 "$VcaMessage" IDYES vca_confirm_yes IDNO vca_confirm_no

vca_confirm_yes:
      StrCpy $DeleteAppDataCheckboxState 1
      Call un.VcaDeleteRegisteredContracts
      Goto vca_confirm_done

vca_confirm_no:
      StrCpy $DeleteAppDataCheckboxState 0

vca_confirm_done:
    ${EndIf}
  ${EndIf}
!macroend
