Unicode true
!ifndef EXE
  !error "makensis -DEXE=... -DOUT=..."
!endif
SetCompressor /SOLID lzma
Name "Bộ gõ TV"
OutFile "${OUT}"
; Cho chọn "mọi người dùng" (cần quyền Admin) hoặc "chỉ tôi".
!define MULTIUSER_EXECUTIONLEVEL Highest
!define MULTIUSER_MUI
!define MULTIUSER_INSTALLMODE_COMMANDLINE
!define MULTIUSER_INSTALLMODE_DEFAULT_CURRENTUSER
!define MULTIUSER_INSTALLMODE_INSTDIR "BoGoTV"
!define MULTIUSER_INSTALLMODE_INSTDIR_REGISTRY_KEY "Software\BoGoTV"
!define MULTIUSER_INSTALLMODE_INSTDIR_REGISTRY_VALUENAME "Dir"
!define MULTIUSER_USE_PROGRAMFILES64
!include MultiUser.nsh
!include MUI2.nsh
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\BoGoTV"
!insertmacro MULTIUSER_PAGE_INSTALLMODE
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
; Mở qua Explorer để bộ gõ chạy với quyền thường, dù bộ cài chạy quyền Admin.
!define MUI_FINISHPAGE_RUN "$WINDIR\explorer.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "$\"$INSTDIR\bogo.exe$\""
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Vietnamese"

!macro CloseApp
  FindWindow $0 "BoGoTV" "BoGoTV"
  ${If} $0 <> 0
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    Sleep 500
  ${EndIf}
!macroend

Function .onInit
  !insertmacro MULTIUSER_INIT
FunctionEnd
Function un.onInit
  !insertmacro MULTIUSER_UNINIT
FunctionEnd

Section "Bộ gõ TV" Main
  SectionIn RO
  !insertmacro CloseApp
  SetOutPath "$INSTDIR"
  File "/oname=bogo.exe" "${EXE}"
  FileOpen $0 "$INSTDIR\installed" w
  FileClose $0
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Bộ gõ TV.lnk" "$INSTDIR\bogo.exe"
  WriteRegStr SHCTX "Software\BoGoTV" "Dir" "$INSTDIR"
  WriteRegStr SHCTX "${UNKEY}" "DisplayName" "Bộ gõ TV"
  WriteRegStr SHCTX "${UNKEY}" "DisplayIcon" "$INSTDIR\bogo.exe"
  WriteRegStr SHCTX "${UNKEY}" "UninstallString" '"$INSTDIR\uninstall.exe" /$MultiUser.InstallMode'
SectionEnd
Section "Khởi động cùng Windows" Auto
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "BoGoTV" '"$INSTDIR\bogo.exe"'
SectionEnd
Section "Uninstall"
  !insertmacro CloseApp
  Delete "$INSTDIR\bogo.exe"
  Delete "$INSTDIR\installed"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Bộ gõ TV.lnk"
  DeleteRegKey SHCTX "${UNKEY}"
  DeleteRegKey SHCTX "Software\BoGoTV"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "BoGoTV"
SectionEnd
