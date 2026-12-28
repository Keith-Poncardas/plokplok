; PlokPlok Windows Branded Installer (NSIS Modern UI 2)
; Per-user installation (zero UAC elevation required) with pre-install embedded plokplok.ico,
; branded wizard bitmaps, PlokPlok.scr screensaver setup, and clean uninstallation.

Unicode True
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

!ifndef PRODUCT_NAME
  !define PRODUCT_NAME "PlokPlok"
!endif
!ifndef PRODUCT_PUBLISHER
  !define PRODUCT_PUBLISHER "PlokPlok Contributors"
!endif
!ifndef PRODUCT_WEBSITE
  !define PRODUCT_WEBSITE "https://keith-poncardas.github.io/plokplok"
!endif
!ifndef PRODUCT_VERSION
  !define PRODUCT_VERSION "0.1.0"
!endif
!ifndef PRODUCT_VI_VERSION
  !define PRODUCT_VI_VERSION "0.1.0.0"
!endif
!ifndef BIN_DIR
  !define BIN_DIR "..\..\target\release"
!endif
!ifndef SCR_STAGING
  !define SCR_STAGING "..\..\target\windows-installer\PlokPlok.scr"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "..\..\target\windows-installer\PlokPlok-${PRODUCT_VERSION}-windows-x64-setup.exe"
!endif

!define REG_APP_KEY "Software\PlokPlok"
!define REG_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\PlokPlok"
!define REG_DESKTOP_KEY "Control Panel\Desktop"

Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\PlokPlok"
InstallDirRegKey HKCU "${REG_APP_KEY}" "InstallDir"
RequestExecutionLevel user
ShowInstDetails show
ShowUnInstDetails show

; PE Version Information on the setup executable itself
VIProductVersion "${PRODUCT_VI_VERSION}"
VIAddVersionKey "ProductName" "${PRODUCT_NAME}"
VIAddVersionKey "CompanyName" "${PRODUCT_PUBLISHER}"
VIAddVersionKey "LegalCopyright" "Dual-licensed under MIT OR Apache-2.0"
VIAddVersionKey "FileDescription" "${PRODUCT_NAME} Setup Installer"
VIAddVersionKey "FileVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "ProductVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "OriginalFilename" "PlokPlok-${PRODUCT_VERSION}-windows-x64-setup.exe"

; Official PlokPlok Branding (visible before installation begins and throughout the wizard)
!define MUI_ABORTWARNING
!define MUI_ICON "..\..\assets\icons\windows\plokplok.ico"
!define MUI_UNICON "..\..\assets\icons\windows\plokplok.ico"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "..\..\assets\icons\windows\nsis-header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "..\..\assets\icons\windows\nsis-header.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\..\assets\icons\windows\nsis-sidebar.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\..\assets\icons\windows\nsis-sidebar.bmp"

!define MUI_WELCOMEPAGE_TITLE "Welcome to ${PRODUCT_NAME} Setup"
!define MUI_WELCOMEPAGE_TEXT "This wizard will install ${PRODUCT_NAME} ${PRODUCT_VERSION}, a lightweight minimalist clock screensaver and settings app.$\r$\n$\r$\nNo administrator privileges are required. Click Next to continue."

!define MUI_LICENSEPAGE_TEXT_TOP "PlokPlok is open-source software dual-licensed under the MIT License or Apache License 2.0 (both licenses are installed alongside the app)."

!define MUI_FINISHPAGE_TITLE "${PRODUCT_NAME} is Ready"
!define MUI_FINISHPAGE_TEXT "${PRODUCT_NAME} has been installed on your computer. Launch PlokPlok Settings to choose your favorite clock style and preview it live."
!define MUI_FINISHPAGE_RUN "$INSTDIR\plokplok.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch PlokPlok Settings"

; Installer Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE-MIT"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller Pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

Section "PlokPlok App & Screensaver (Required)" SecCore
  SectionIn RO

  SetOutPath "$INSTDIR"
  File "${BIN_DIR}\plokplok.exe"
  File /oname=PlokPlok.scr "${SCR_STAGING}"
  File "..\..\LICENSE-MIT"
  File "..\..\LICENSE-APACHE"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Start Menu shortcuts using official embedded PlokPlok icon
  CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk" "$INSTDIR\plokplok.exe" "" "$INSTDIR\plokplok.exe" 0
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall ${PRODUCT_NAME}.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\uninstall.exe" 0

  ; Application install path metadata
  WriteRegStr HKCU "${REG_APP_KEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${REG_APP_KEY}" "Version" "${PRODUCT_VERSION}"

  ; Per-user Add / Remove Programs entry with official PlokPlok icon
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0

  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "URLInfoAbout" "${PRODUCT_WEBSITE}"
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\plokplok.exe,0"
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${REG_UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${REG_UNINSTALL_KEY}" "EstimatedSize" "$0"
  WriteRegDWORD HKCU "${REG_UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${REG_UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Desktop Shortcut" SecDesktop
  CreateShortCut "$DESKTOP\${PRODUCT_NAME}.lnk" "$INSTDIR\plokplok.exe" "" "$INSTDIR\plokplok.exe" 0
SectionEnd

Section "Set as Active Windows Screensaver" SecScreensaver
  WriteRegStr HKCU "${REG_DESKTOP_KEY}" "SCRNSAVE.EXE" "$INSTDIR\PlokPlok.scr"
  WriteRegStr HKCU "${REG_DESKTOP_KEY}" "ScreenSaveActive" "1"

  ; Preserve any existing non-zero idle timeout; fall back to 10 minutes (600s) if unset
  ClearErrors
  ReadRegStr $1 HKCU "${REG_DESKTOP_KEY}" "ScreenSaveTimeOut"
  ${If} ${Errors}
  ${OrIf} $1 == ""
  ${OrIf} $1 == "0"
    WriteRegStr HKCU "${REG_DESKTOP_KEY}" "ScreenSaveTimeOut" "600"
  ${EndIf}

  ; Notify Windows immediately via SPI_SETSCREENSAVEACTIVE (17), SPIF_UPDATEINIFILE|SPIF_SENDCHANGE (3)
  System::Call 'user32::SystemParametersInfoW(i 17, i 1, p 0, i 3)'
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} "Installs the PlokPlok management app, native Windows screensaver, Start Menu shortcuts, and uninstaller."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Adds a branded PlokPlok shortcut to your Desktop."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecScreensaver} "Activates PlokPlok as your active per-user Windows screensaver right away."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  ; Only clear SCRNSAVE.EXE when it still points to this PlokPlok installation
  ClearErrors
  ReadRegStr $0 HKCU "${REG_DESKTOP_KEY}" "SCRNSAVE.EXE"
  ${IfNot} ${Errors}
    ${If} $0 == "$INSTDIR\PlokPlok.scr"
      DeleteRegValue HKCU "${REG_DESKTOP_KEY}" "SCRNSAVE.EXE"
      WriteRegStr HKCU "${REG_DESKTOP_KEY}" "ScreenSaveActive" "0"
      System::Call 'user32::SystemParametersInfoW(i 17, i 0, p 0, i 3)'
    ${EndIf}
  ${EndIf}

  ; Remove shortcuts
  Delete "$DESKTOP\${PRODUCT_NAME}.lnk"
  Delete "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk"
  Delete "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall ${PRODUCT_NAME}.lnk"
  RMDir "$SMPROGRAMS\${PRODUCT_NAME}"

  ; Remove installed files (user config under %APPDATA%\PlokPlok is intentionally preserved)
  Delete "$INSTDIR\plokplok.exe"
  Delete "$INSTDIR\PlokPlok.scr"
  Delete "$INSTDIR\LICENSE-MIT"
  Delete "$INSTDIR\LICENSE-APACHE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  ; Remove per-user registry entries
  DeleteRegKey HKCU "${REG_UNINSTALL_KEY}"
  DeleteRegKey HKCU "${REG_APP_KEY}"
SectionEnd
