Unicode true
!ifndef EXE
  !error "makensis -DEXE=... -DOUT=..."
!endif
SetCompressor /SOLID lzma
Name "Dấu Key"
OutFile "${OUT}"
; Cho chọn "mọi người dùng" (cần quyền Admin) hoặc "chỉ tôi".
!define MULTIUSER_EXECUTIONLEVEL Highest
!define MULTIUSER_MUI
!define MULTIUSER_INSTALLMODE_COMMANDLINE
!define MULTIUSER_INSTALLMODE_DEFAULT_CURRENTUSER
!define MULTIUSER_INSTALLMODE_INSTDIR "DauKey"
!define MULTIUSER_INSTALLMODE_INSTDIR_REGISTRY_KEY "Software\DauKey"
!define MULTIUSER_INSTALLMODE_INSTDIR_REGISTRY_VALUENAME "Dir"
!ifdef X64
  !define MULTIUSER_USE_PROGRAMFILES64
!endif
!include MultiUser.nsh
!include MUI2.nsh
!define MUI_ICON "../win/icons/app.ico"
!define MUI_UNICON "../win/icons/app.ico"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DauKey"
!insertmacro MULTIUSER_PAGE_INSTALLMODE
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
; Mở qua Explorer để bộ gõ chạy với quyền thường, dù bộ cài chạy quyền Admin.
!define MUI_FINISHPAGE_RUN "$WINDIR\explorer.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "$\"$INSTDIR\daukey.exe$\""
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Vietnamese"

!macro CloseApp
  FindWindow $0 "DauKey" "DauKey"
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

Section "Dấu Key" Main
  SectionIn RO
  !insertmacro CloseApp
  SetOutPath "$INSTDIR"
  File "/oname=daukey.exe" "${EXE}"
  FileOpen $0 "$INSTDIR\installed" w
  FileClose $0
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Dấu Key.lnk" "$INSTDIR\daukey.exe"
  WriteRegStr SHCTX "Software\DauKey" "Dir" "$INSTDIR"
  WriteRegStr SHCTX "${UNKEY}" "DisplayName" "Dấu Key"
  WriteRegStr SHCTX "${UNKEY}" "DisplayIcon" "$INSTDIR\daukey.exe"
  WriteRegStr SHCTX "${UNKEY}" "UninstallString" '"$INSTDIR\uninstall.exe" /$MultiUser.InstallMode'
SectionEnd
Section "Khởi động cùng Windows" Auto
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "DauKey" '"$INSTDIR\daukey.exe" /khay'
SectionEnd
Section "Uninstall"
  !insertmacro CloseApp
  Delete "$INSTDIR\daukey.exe"
  Delete "$INSTDIR\installed"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Dấu Key.lnk"
  DeleteRegKey SHCTX "${UNKEY}"
  DeleteRegKey SHCTX "Software\DauKey"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "DauKey"
SectionEnd
