; Per-user setup for PicPic.
; makensis /DVERSION=<x.y.z> /DSRCDIR=<folder with exe and dlls> /DOUTFILE=<path> installer\PicPic.nsi

!ifndef VERSION | SRCDIR | OUTFILE
  !error "Define VERSION, SRCDIR and OUTFILE"
!endif

Unicode true
SetCompressor /SOLID lzma
RequestExecutionLevel user
; A file that cannot be written fails the setup instead of being skipped into a mixed install.
AllowSkipFiles off

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\PicPic"

Name "PicPic"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\PicPic"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "PicPic"
VIAddVersionKey "CompanyName" "Mithun Wijayasiri"
VIAddVersionKey "FileDescription" "PicPic Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2022 Dragon, 2026 Mithun Wijayasiri"

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

; makensis runs from the script folder, so this path is relative to it (${__FILEDIR__} breaks on a relative script path).
!define MUI_ICON "..\app\assets\PicPic.ico"
!define MUI_UNICON "..\app\assets\PicPic.ico"

!define MUI_FINISHPAGE_RUN "$INSTDIR\PicPic.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch PicPic"
; The installed copy opens even while another one runs, as after /RELAUNCH.
!define MUI_FINISHPAGE_RUN_PARAMETERS "--new-window"

; No directory page: the folder is always the default one, so updates and the app's install check find it.
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_COMPONENTS
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ; The updating app passes its pid: wait for it to exit so its exe and dlls can be replaced.
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/WAITPID=" $R1
  ${IfNot} ${Errors}
    IntOp $R1 $R1 + 0
    System::Call 'kernel32::OpenProcess(i 0x100000, i 0, i R1) p.r1'
    ${If} $1 P<> 0
      System::Call 'kernel32::WaitForSingleObject(p r1, i 30000) i.r2'
      System::Call 'kernel32::CloseHandle(p r1)'
      ; WAIT_TIMEOUT: the app still holds its files, leave the old install intact.
      ${If} $2 = 0x102
        Abort
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Section "Install"
  ; Several windows can be open, each its own process: any of them locks the exe and dlls, so check before replacing anything.
  ${If} ${FileExists} "$INSTDIR\PicPic.exe"
    retry:
    ClearErrors
    FileOpen $0 "$INSTDIR\PicPic.exe" a
    ${If} ${Errors}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Close PicPic and click Retry." /SD IDCANCEL IDRETRY retry
      Abort
    ${EndIf}
    FileClose $0
  ${EndIf}

  SetOutPath "$INSTDIR"
  File "${SRCDIR}\PicPic.exe"
  File "${SRCDIR}\*.dll"
  ; The licenses of PicPic and of what it ships ask for their texts to go out with the binaries.
  File "..\LICENSE"
  File "..\THIRD-PARTY-NOTICES.txt"
  ; The icon font is embedded in the exe: MIT asks for its notice to ship with it.
  File "..\app\assets\FluentSystemIcons-LICENSE.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortcut "$SMPROGRAMS\PicPic.lnk" "$INSTDIR\PicPic.exe"

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "PicPic"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Mithun Wijayasiri"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\PicPic.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" "$\"$INSTDIR\Uninstall.exe$\" /S"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0

  ExecWait '"$INSTDIR\PicPic.exe" --register'

  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/RELAUNCH" $R1
  ${IfNot} ${Errors}
    ; Without the switch a PicPic running from another folder (the portable copy) would come to the front instead of the new version.
    Exec '"$INSTDIR\PicPic.exe" --new-window'
  ${EndIf}
SectionEnd

Section "un.PicPic"
  SectionIn RO
  ExecWait '"$INSTDIR\PicPic.exe" --unregister'

  Delete "$SMPROGRAMS\PicPic.lnk"
  Delete "$INSTDIR\PicPic.exe"
  Delete "$INSTDIR\*.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\FluentSystemIcons-LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  ; Only the app's own update cache, and its parent if that leaves it empty.
  RMDir /r "$LOCALAPPDATA\PicPic\updates"
  RMDir "$LOCALAPPDATA\PicPic"

  ; Settings under Software\Mithun Wijayasiri\PicPic are kept on purpose.
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd

; Unticked: the picture on the desktop may be this file. A silent uninstall keeps it too.
Section /o "un.Saved wallpaper"
  RMDir /r "$LOCALAPPDATA\PicPic\wallpaper"
  RMDir "$LOCALAPPDATA\PicPic"
SectionEnd
