; DBSutra Windows NSIS Installer Script (x64 & ARM64)
!include "MUI2.nsh"

!ifndef TARGET_EXE
  !define TARGET_EXE "..\..\..\target\release\dbsutra.exe"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "..\..\..\dist\windows\DBSutra-Setup.exe"
!endif
!ifndef VERSION
  !define VERSION "0.1.0"
!endif

Name "DBSutra"
OutFile "${OUT_FILE}"
Unicode True
InstallDir "$LOCALAPPDATA\Programs\DBSutra"
InstallDirRegKey HKCU "Software\DBSutra" "InstallDir"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\dbsutra.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "DBSutra Core" SecCore
  SetOutPath "$INSTDIR"
  File "${TARGET_EXE}"

  WriteRegStr HKCU "Software\DBSutra" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DBSutra" "DisplayName" "DBSutra"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DBSutra" "Publisher" "Amit Anand"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DBSutra" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DBSutra" "DisplayVersion" "${VERSION}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\DBSutra"
  CreateShortcut "$SMPROGRAMS\DBSutra\DBSutra.lnk" "$INSTDIR\dbsutra.exe"
  CreateShortcut "$DESKTOP\DBSutra.lnk" "$INSTDIR\dbsutra.exe"
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\DBSutra\DBSutra.lnk"
  RMDir "$SMPROGRAMS\DBSutra"
  Delete "$DESKTOP\DBSutra.lnk"
  Delete "$INSTDIR\dbsutra.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DBSutra"
  DeleteRegKey HKCU "Software\DBSutra"
SectionEnd
