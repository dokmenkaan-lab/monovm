!include "MUI2.nsh"

Name "MonoVM"
OutFile "..\..\dist\monovm-windows-x86_64.exe"
InstallDir "$LOCALAPPDATA\MonoVM"
RequestExecutionLevel user

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  SetOutPath "$INSTDIR"
  File "..\..\target\release\monovm.exe"
  File "launch-ui.cmd"
  CreateDirectory "$SMPROGRAMS\MonoVM"
  CreateShortcut "$SMPROGRAMS\MonoVM\MonoVM.lnk" "$INSTDIR\launch-ui.cmd"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\monovm.exe"
  Delete "$INSTDIR\launch-ui.cmd"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\MonoVM\MonoVM.lnk"
  RMDir "$SMPROGRAMS\MonoVM"
  RMDir "$INSTDIR"
SectionEnd
