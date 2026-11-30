;NSIS Modern User Interface
;TwinCAN DBC Comparison Tool Installer
;Copyright (C) 2025-2026 JP-MAKERS

;--------------------------------
;Include Modern UI

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

;--------------------------------
;General

!ifndef VERSION
  !define VERSION "2.0.0"
!endif

!ifndef EXE_PATH
  !if /FileExists "..\target\x86_64-pc-windows-gnu\release\twincan.exe"
    !define EXE_PATH "..\target\x86_64-pc-windows-gnu\release\twincan.exe"
  !else
    !if /FileExists "..\target\x86_64-pc-windows-msvc\release\twincan.exe"
      !define EXE_PATH "..\target\x86_64-pc-windows-msvc\release\twincan.exe"
    !else
      !define EXE_PATH "..\target\release\twincan.exe"
    !endif
  !endif
!endif

;Name and file
Name "TwinCAN v${VERSION} Setup"
OutFile "TwinCAN_Setup.exe"
Unicode True

;Default installation folder (64-bit)
InstallDir "$PROGRAMFILES64\TwinCAN"

;Get installation folder from registry if available
InstallDirRegKey HKCU "Software\JP-MAKERS\TwinCAN" ""

;Request application privileges for Windows
RequestExecutionLevel admin

;Compression
SetCompressor /SOLID lzma

;--------------------------------
;Interface Settings

!define MUI_ABORTWARNING
!define MUI_ICON "graphics\icon.ico"
!define MUI_UNICON "graphics\icon.ico"

;Header image (150x57 pixels, 24-bit BMP)
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "graphics\header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "graphics\header.bmp"

;Welcome/Finish page images
!define MUI_WELCOMEFINISHPAGE_BITMAP "graphics\wizard.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "graphics\wizard.bmp"

;Welcome page
!define MUI_WELCOMEPAGE_TITLE "$(WELCOME_TITLE)"
!define MUI_WELCOMEPAGE_TEXT "$(WELCOME_TEXT)"

;License page
!define MUI_LICENSEPAGE_TEXT_TOP "$(LICENSE_TOP)"
!define MUI_LICENSEPAGE_TEXT_BOTTOM "$(LICENSE_BOTTOM)"

;Components page
!define MUI_COMPONENTSPAGE_TEXT_TOP "$(COMPONENTS_TEXT)"

;Directory page
!define MUI_DIRECTORYPAGE_TEXT_TOP "$(DIRECTORY_TEXT)"

;Finish page
!define MUI_FINISHPAGE_TITLE "$(FINISH_TITLE)"
!define MUI_FINISHPAGE_TEXT "$(FINISH_TEXT)"
!define MUI_FINISHPAGE_RUN "$INSTDIR\TwinCAN.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(FINISH_RUN)"

;Uninstall confirm page
!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(UNINST_TEXT)"

;--------------------------------
;Language Selection Dialog Settings
!define MUI_LANGDLL_ALWAYSSHOW
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "Software\JP-MAKERS\TwinCAN"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

;--------------------------------
;Pages

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

;--------------------------------
;Languages

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "Portuguese"

;Language files
!include "lang\English.nsh"
!include "lang\French.nsh"
!include "lang\German.nsh"
!include "lang\Spanish.nsh"
!include "lang\Italian.nsh"
!include "lang\Japanese.nsh"
!include "lang\SimpChinese.nsh"
!include "lang\Portuguese.nsh"

;--------------------------------
;Installer Sections

Section "TwinCAN Application" SecMain
  SectionIn RO
  SetShellVarContext all

  SetOutPath "$INSTDIR"

  ;Add application files
  File "/oname=TwinCAN.exe" "${EXE_PATH}"
  File "..\README.md"
  File "..\LICENSE"
  File "graphics\icon.ico"

  ;Store installation folder
  WriteRegStr HKCU "Software\JP-MAKERS\TwinCAN" "" "$INSTDIR"

  ;Create uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ;Calculate installed size for Add/Remove Programs
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0

  ;Register with Add/Remove Programs
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "DisplayName" "TwinCAN DBC Comparison Tool"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "Publisher" "JP-MAKERS"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "EstimatedSize" $0
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN" "NoRepair" 1

  ;File associations for .dbc files
  WriteRegStr HKCR ".dbc" "" "TwinCAN.DBC"
  WriteRegStr HKCR "TwinCAN.DBC" "" "DBC Database File"
  WriteRegStr HKCR "TwinCAN.DBC\DefaultIcon" "" "$INSTDIR\icon.ico"
  WriteRegStr HKCR "TwinCAN.DBC\shell" "" "open"
  WriteRegStr HKCR "TwinCAN.DBC\shell\open" "" "Open with TwinCAN"
  WriteRegStr HKCR "TwinCAN.DBC\shell\open\command" "" '"$INSTDIR\TwinCAN.exe" "%1"'
  System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
SectionEnd

Section "Start Menu Shortcuts" SecStartMenu
  SetShellVarContext all
  CreateDirectory "$SMPROGRAMS\TwinCAN"
  CreateShortcut "$SMPROGRAMS\TwinCAN\TwinCAN.lnk" "$INSTDIR\TwinCAN.exe" "" "$INSTDIR\icon.ico"
  CreateShortcut "$SMPROGRAMS\TwinCAN\Uninstall TwinCAN.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\icon.ico"
  CreateShortcut "$SMPROGRAMS\TwinCAN\TwinCAN README.lnk" "$INSTDIR\README.md" "" "$INSTDIR\icon.ico"
SectionEnd

Section "Desktop Shortcut" SecDesktop
  SetShellVarContext all
  CreateShortcut "$DESKTOP\TwinCAN.lnk" "$INSTDIR\TwinCAN.exe" "" "$INSTDIR\icon.ico"
SectionEnd

;--------------------------------
;Descriptions

LangString DESC_SecMain ${LANG_ENGLISH} "The core TwinCAN application files (required)."
LangString DESC_SecMain ${LANG_FRENCH} "Les fichiers principaux de l'application TwinCAN (requis)."
LangString DESC_SecMain ${LANG_GERMAN} "Die Hauptanwendungsdateien von TwinCAN (erforderlich)."
LangString DESC_SecMain ${LANG_SPANISH} "Los archivos principales de la aplicación TwinCAN (requerido)."
LangString DESC_SecMain ${LANG_ITALIAN} "I file principali dell'applicazione TwinCAN (richiesto)."
LangString DESC_SecMain ${LANG_JAPANESE} "TwinCAN コアアプリケーションファイル（必須）。"
LangString DESC_SecMain ${LANG_SIMPCHINESE} "TwinCAN 核心应用程序文件（必需）。"
LangString DESC_SecMain ${LANG_PORTUGUESE} "Os arquivos principais do aplicativo TwinCAN (obrigatório)."

LangString DESC_SecStartMenu ${LANG_ENGLISH} "Create shortcuts in the Start Menu."
LangString DESC_SecStartMenu ${LANG_FRENCH} "Créer des raccourcis dans le menu Démarrer."
LangString DESC_SecStartMenu ${LANG_GERMAN} "Verknüpfungen im Startmenü erstellen."
LangString DESC_SecStartMenu ${LANG_SPANISH} "Crear accesos directos en el Menú Inicio."
LangString DESC_SecStartMenu ${LANG_ITALIAN} "Crea collegamenti nel Menu Start."
LangString DESC_SecStartMenu ${LANG_JAPANESE} "スタートメニューにショートカットを作成します。"
LangString DESC_SecStartMenu ${LANG_SIMPCHINESE} "在开始菜单中创建快捷方式。"
LangString DESC_SecStartMenu ${LANG_PORTUGUESE} "Criar atalhos no Menu Iniciar."

LangString DESC_SecDesktop ${LANG_ENGLISH} "Create a shortcut on the Desktop."
LangString DESC_SecDesktop ${LANG_FRENCH} "Créer un raccourci sur le Bureau."
LangString DESC_SecDesktop ${LANG_GERMAN} "Verknüpfung auf dem Desktop erstellen."
LangString DESC_SecDesktop ${LANG_SPANISH} "Crear un acceso directo en el Escritorio."
LangString DESC_SecDesktop ${LANG_ITALIAN} "Crea un collegamento sul Desktop."
LangString DESC_SecDesktop ${LANG_JAPANESE} "デスクトップにショートカットを作成します。"
LangString DESC_SecDesktop ${LANG_SIMPCHINESE} "在桌面上创建快捷方式。"
LangString DESC_SecDesktop ${LANG_PORTUGUESE} "Criar um atalho na Área de Trabalho."

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} $(DESC_SecMain)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecStartMenu} $(DESC_SecStartMenu)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

;--------------------------------
;Uninstaller Section

Section "Uninstall"
  SetShellVarContext all

  ;Remove files and uninstaller
  Delete "$INSTDIR\TwinCAN.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  ;Remove Start Menu launcher
  Delete "$SMPROGRAMS\TwinCAN\TwinCAN.lnk"
  Delete "$SMPROGRAMS\TwinCAN\Uninstall TwinCAN.lnk"
  Delete "$SMPROGRAMS\TwinCAN\TwinCAN README.lnk"
  RMDir "$SMPROGRAMS\TwinCAN"

  ;Remove Desktop shortcut
  Delete "$DESKTOP\TwinCAN.lnk"

  ;Remove registry keys
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinCAN"
  DeleteRegKey HKCU "Software\JP-MAKERS\TwinCAN"

  ;Remove file associations only if owned by TwinCAN
  ReadRegStr $0 HKCR ".dbc" ""
  ${If} $0 == "TwinCAN.DBC"
    DeleteRegKey HKCR ".dbc"
  ${EndIf}
  DeleteRegKey HKCR "TwinCAN.DBC"
  System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
SectionEnd

;--------------------------------
;Functions

Function .onInit
  SetRegView 64
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

Function un.onInit
  SetRegView 64
  !insertmacro MUI_UNGETLANGUAGE
FunctionEnd
