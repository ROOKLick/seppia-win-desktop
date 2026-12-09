Target {{installer_target}}
Unicode {{unicode}}
ManifestDPIAware true
; Add in `dpiAwareness` `PerMonitorV2` to manifest for Windows 10 1607+ (note this should not affect lower versions since they should be able to ignore this and pick up `dpiAware` `true` set by `ManifestDPIAware true`)
; Currently undocumented on NSIS's website but is in the Docs folder of source tree, see
; https://github.com/kichik/nsis/blob/5fc0b87b819a9eec006df4967d08e522ddd651c9/Docs/src/attributes.but#L286-L300
; https://github.com/tauri-apps/tauri/pull/10106
ManifestDPIAwareness PerMonitorV2

!if "{{compression}}" == "none"
  SetCompress off
!else
  ; Set the compression algorithm. We default to LZMA.
  SetCompressor /SOLID "{{compression}}"
!endif

; Keep above !include to stay ahead of any plugin command
; see https://github.com/tauri-apps/tauri/pull/15422#discussion_r3289239624
{{#if signed_plugins_path}}
!addplugindir "{{signed_plugins_path}}"
{{else}}
{{#each additional_plugins_paths}}
!addplugindir "{{this}}"
{{/each}}
{{/if}}

!include MUI2.nsh
!include FileFunc.nsh
!include x64.nsh
!include WordFunc.nsh
!include "FileAssociation.nsh"
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"
!include "Win\RestartManager.nsh"
!include "StrFunc.nsh"
${StrCase}
${StrLoc}

; The tauri directory, i.e. the one holding `tauri.conf.json`. Defined here
; rather than with the other defines below because the installer hooks are
; included on the next line and a hook can only use what is already defined,
; and pointing at a file kept next to the config is what a hook needs it for:
;   !define MUI_UNICON "${TAURIDIR}\nsis\uninstall.ico"
{{#if tauri_dir}}
!define TAURIDIR "{{tauri_dir}}"
{{/if}}

{{#if installer_hooks}}
!include "{{installer_hooks}}"
{{/if}}

!define MANUFACTURER "{{manufacturer}}"
!define PRODUCTNAME "{{product_name}}"
!define VERSION "{{version}}"
!define VERSIONWITHBUILD "{{version_with_build}}"
!define HOMEPAGE "{{homepage}}"
!define INSTALLMODE "{{install_mode}}"
!define LICENSE "{{license}}"
!define INSTALLERICON "{{installer_icon}}"
!define SIDEBARIMAGE "{{sidebar_image}}"
!define HEADERIMAGE "{{header_image}}"
!define UNINSTALLERICON "{{uninstaller_icon}}"
!define UNINSTALLERHEADERIMAGE "{{uninstaller_header_image}}"
!define MAINBINARYNAME "{{main_binary_name}}"
!define MAINBINARYSRCPATH "{{main_binary_path}}"
!define BUNDLEID "{{bundle_id}}"
!define COPYRIGHT "{{copyright}}"
!define OUTFILE "{{out_file}}"
!define ARCH "{{arch}}"
!define ALLOWDOWNGRADES "{{allow_downgrades}}"
!define DISPLAYLANGUAGESELECTOR "{{display_language_selector}}"
!define INSTALLWEBVIEW2MODE "{{install_webview2_mode}}"
!define WEBVIEW2INSTALLERARGS "{{webview2_installer_args}}"
!define WEBVIEW2BOOTSTRAPPERPATH "{{webview2_bootstrapper_path}}"
!define WEBVIEW2INSTALLERPATH "{{webview2_installer_path}}"
!define MINIMUMWEBVIEW2VERSION "{{minimum_webview2_version}}"
!define WINDOWSUNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define UNINSTKEY "${WINDOWSUNINSTKEY}\${PRODUCTNAME}"
!define MANUKEY "Software\${MANUFACTURER}"
!define MANUPRODUCTKEY "${MANUKEY}\${PRODUCTNAME}"
!define UNINSTALLERSIGNCOMMAND "{{uninstaller_sign_cmd}}"
!define ESTIMATEDSIZE "{{estimated_size}}"
!define STARTMENUFOLDER "{{start_menu_folder}}"

# additional plugins
;
; Keep above the includes below, they use plugin commands
!addplugindir "${ADDITIONALPLUGINSPATH}"

; Command line arguments without the executable path
Var InstallerArgs

; Command line flags, set to 1 when the flag was passed to the installer
Var PassiveMode    ; /P
Var UpdateMode     ; /UPDATE
Var NoShortcutMode ; /NS

; Start menu folder picked in the start menu page,
; also used by the uninstaller to find the shortcut to delete
Var AppStartMenuFolder

; Uninstall registry key of a previous WiX installation,
; empty when we are not migrating away from WiX
Var WixUninstallKey

; Install directory of a previous installation, read from the registry
Var PreviousInstallDir

; Main binary name of a previous installation, read from the registry.
; We used to use the product name as main binary name,
; so this is not necessarily `${MAINBINARYNAME}.exe`
Var OldMainBinaryName

; Install directory passed with `/D=`, empty if there is none.
; Kept because `MULTIUSER_INIT` overwrites $INSTDIR when install mode is `both`
Var CmdLineInstallDir

; Version of a previous installation, empty if there is none
Var ExistingVersion

; How ${VERSION} compares to the version of a previous installation,
; 0 if equal, 1 if we are upgrading and -1 if we are downgrading
Var VersionCompareResult

; Macros and variables only, with no instructions and no dependency on installer
; state, so that they stay safe to include from anywhere in a template
!include "console.nsh"
!include "context.nsh"
!include "dpi.nsh"
!include "process.nsh"
!include "shell.nsh"

; Functions built on top of the macros above
!include "shortcuts.nsh"

Name "${PRODUCTNAME}"
BrandingText "${COPYRIGHT}"
OutFile "${OUTFILE}"

; We don't actually use this value as default install path,
; it's just for nsis to append the product name folder in the directory selector
; https://nsis.sourceforge.io/Reference/InstallDir
!define PLACEHOLDER_INSTALL_DIR "placeholder\${PRODUCTNAME}"
InstallDir "${PLACEHOLDER_INSTALL_DIR}"

VIProductVersion "${VERSIONWITHBUILD}"
VIAddVersionKey "ProductName" "${PRODUCTNAME}"
VIAddVersionKey "FileDescription" "${PRODUCTNAME}"
VIAddVersionKey "LegalCopyright" "${COPYRIGHT}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

; Uninstaller signing command
!if "${UNINSTALLERSIGNCOMMAND}" != ""
  !uninstfinalize '${UNINSTALLERSIGNCOMMAND}'
!endif

; Handle install mode, `perUser`, `perMachine` or `both`
!if "${INSTALLMODE}" == "perMachine"
  RequestExecutionLevel admin
!endif

!if "${INSTALLMODE}" == "currentUser"
  RequestExecutionLevel user
!endif

!if "${INSTALLMODE}" == "both"
  !define MULTIUSER_MUI
  !define MULTIUSER_INSTALLMODE_INSTDIR "${PRODUCTNAME}"
  !define MULTIUSER_INSTALLMODE_COMMANDLINE
  !if "${ARCH}" == "x64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !else if "${ARCH}" == "arm64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !endif
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_KEY "${UNINSTKEY}"
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_VALUENAME "CurrentUser"
  !define MULTIUSER_INSTALLMODEPAGE_SHOWUSERNAME
  !define MULTIUSER_INSTALLMODE_FUNCTION SetMultiUserInstallLocation
  !define MULTIUSER_EXECUTIONLEVEL Highest
  !include MultiUser.nsh
!endif

; Installer icon, unless an installer hook already defined one
!if "${INSTALLERICON}" != ""
  !ifndef MUI_ICON
    !define MUI_ICON "${INSTALLERICON}"
  !endif
!endif

; Installer sidebar image
!if "${SIDEBARIMAGE}" != ""
  !define MUI_WELCOMEFINISHPAGE_BITMAP "${SIDEBARIMAGE}"
!endif

; Enable header images for installer and uninstaller pages when either image is configured.
!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
!else if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
!endif

; Installer header image
!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_BITMAP "${HEADERIMAGE}"
!endif

; Uninstaller header image
!if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_UNBITMAP "${UNINSTALLERHEADERIMAGE}"
!endif

; Uninstaller icon, unless an installer hook already defined one
!if "${UNINSTALLERICON}" != ""
  !ifndef MUI_UNICON
    !define MUI_UNICON "${UNINSTALLERICON}"
  !endif
!endif

; Define registry key to store installer language
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "${MANUPRODUCTKEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

; ---------------------------------------------------------------
; Seppia industrial dark theme (matches the app's graphite/orange UI)
; ---------------------------------------------------------------
!include "WinMessages.nsh"
; official MUI2 theme colors — consumed by every standard page's own
; SetCtlColors calls (welcome/finish/directory/startmenu/instfiles)
!define MUI_TEXTCOLOR E8EAED
!define MUI_BGCOLOR 131619
; header text sits directly on the dark header image
!define MUI_HEADER_TRANSPARENT_TEXT
; page-specific controls (resource-dialog pages)
!define MUI_DIRECTORYPAGE_TEXTCOLOR E8EAED
!define MUI_DIRECTORYPAGE_BGCOLOR 131619
!define MUI_STARTMENUPAGE_TEXTCOLOR E8EAED
!define MUI_STARTMENUPAGE_BGCOLOR 131619
!define SE_BG 0x131619
!define SE_TEXT 0xE8EAED
!define SE_MUTED 0x9AA4AD
!define SE_EDITBG 0x1B2026
; language ids (usable before the MUI_LANGUAGE block loads the LANG_* defines)
!define SE_LANG_ZH 2052
!define SE_LANG_EN 1033

Var hSeppiaFont
Var hCreditsFont
Var LicenseEdit
Var LicenseAccept

Function LicensePageCreate
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(SE_LICENSE_TITLE)" "$(SE_LICENSE_SUBTITLE)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ; dark page background (each Page custom gets a fresh 1018 dialog that does
  ; not inherit the GUIINIT coloring)
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}

  nsDialogs::CreateControl EDIT "${DEFAULT_STYLES}|${WS_TABSTOP}|${WS_VSCROLL}|${ES_MULTILINE}" "${WS_EX_WINDOWEDGE}" 0 14u 100% 102u ""
  Pop $LicenseEdit
  SetCtlColors $LicenseEdit ${SE_TEXT} ${SE_EDITBG}
  SendMessage $LicenseEdit ${WM_SETFONT} $hSeppiaFont 1

  ; pack both clean (BOM-free) language copies — the {{license}} copy injected
  ; by the bundler carries a UTF-8 BOM that renders as garbage in the ANSI edit
  File /oname=$PLUGINSDIR\seppia-license-zh.txt "..\..\..\..\..\installer\assets\license-zh.txt"
  File /oname=$PLUGINSDIR\seppia-license-en.txt "..\..\..\..\..\installer\assets\license-en.txt"
  ${If} $LANGUAGE == ${SE_LANG_ZH}
    StrCpy $R9 "$PLUGINSDIR\seppia-license-zh.txt"
  ${Else}
    StrCpy $R9 "$PLUGINSDIR\seppia-license-en.txt"
  ${EndIf}
  FileOpen $4 "$R9" r
  ${If} $4 != ""
    ClearErrors
    ${Do}
      FileRead $4 $0
      ${IfThen} ${Errors} ${|} ${ExitDo} ${|}
      SendMessage $LicenseEdit ${EM_REPLACESEL} 1 "STR:$0"
    ${Loop}
    FileClose $4
  ${EndIf}
  SendMessage $LicenseEdit ${EM_SETREADONLY} 1 0
  SendMessage $LicenseEdit ${EM_SETSEL} 0 0

  ; checkbox keeps the SYSTEM look (light face, black text) — a light text
  ; color here would be invisible against the light checkbox face
  ${NSD_CreateCheckbox} 0 120u 100% 12u "$(SE_LICENSE_ACCEPT)"
  Pop $LicenseAccept
  SendMessage $LicenseAccept ${WM_SETFONT} $hSeppiaFont 1

  GetDlgItem $0 $HWNDPARENT 1037
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1
  GetDlgItem $0 $HWNDPARENT 1038
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  nsDialogs::Show
FunctionEnd

Function LicensePageLeave
  ${NSD_GetState} $LicenseAccept $0
  ${If} $0 != ${BST_CHECKED}
    MessageBox MB_ICONEXCLAMATION|MB_OK "$(SE_LICENSE_REFUSE)"
    Abort
  ${EndIf}
FunctionEnd

Function SeppiaStyleAll
  SetCtlColors $HWNDPARENT ${SE_TEXT} ${SE_BG}
FunctionEnd

Function onGuiInit
  CreateFont $hSeppiaFont "Bahnschrift" 9
  Call SeppiaStyleAll
FunctionEnd
!define MUI_CUSTOMFUNCTION_GUIINIT onGuiInit

Function onPageShow
  Call SeppiaStyleAll
  ; header texts (1037/1038) exist on every MUI page
  GetDlgItem $0 $HWNDPARENT 1037
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1
  GetDlgItem $0 $HWNDPARENT 1038
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1
  ; welcome page
  StrCpy $R9 $mui.WelcomePage.Title
  ${If} $R9 != 0
    SetCtlColors $mui.WelcomePage.Title ${SE_TEXT} ${SE_BG}
    SendMessage $mui.WelcomePage.Title ${WM_SETFONT} $mui.WelcomePage.Title.Font 1
    SetCtlColors $mui.WelcomePage.Text ${SE_TEXT} ${SE_BG}
    SendMessage $mui.WelcomePage.Text ${WM_SETFONT} $hSeppiaFont 1
  ${EndIf}
  ; finish page
  StrCpy $R9 $mui.FinishPage.Title
  ${If} $R9 != 0
    SetCtlColors $mui.FinishPage.Title ${SE_TEXT} ${SE_BG}
    SendMessage $mui.FinishPage.Title ${WM_SETFONT} $mui.FinishPage.Title.Font 1
    SetCtlColors $mui.FinishPage.Text ${SE_TEXT} ${SE_BG}
    SendMessage $mui.FinishPage.Text ${WM_SETFONT} $hSeppiaFont 1
  ${EndIf}
  ; directory page
  StrCpy $R9 $mui.DirectoryPage.Text
  ${If} $R9 != 0
    SetCtlColors $mui.DirectoryPage.Text ${SE_TEXT} ${SE_BG}
    SendMessage $mui.DirectoryPage.Text ${WM_SETFONT} $hSeppiaFont 1
    SetCtlColors $mui.DirectoryPage.DirectoryBox ${SE_TEXT} ${SE_BG}
    SetCtlColors $mui.DirectoryPage.Directory ${SE_TEXT} ${SE_EDITBG}
    SendMessage $mui.DirectoryPage.Directory ${WM_SETFONT} $hSeppiaFont 1
    SetCtlColors $mui.DirectoryPage.SpaceRequired ${SE_MUTED} ${SE_BG}
    SetCtlColors $mui.DirectoryPage.SpaceAvailable ${SE_MUTED} ${SE_BG}
  ${EndIf}
  ; start menu page
  StrCpy $R9 $mui.StartMenuPage.Location
  ${If} $R9 != 0
    SetCtlColors $mui.StartMenuPage.Location ${SE_TEXT} ${SE_BG}
    SendMessage $mui.StartMenuPage.Location ${WM_SETFONT} $hSeppiaFont 1
  ${EndIf}
  ; install files page
  StrCpy $R9 $mui.InstFilesPage.Text
  ${If} $R9 != 0
    SetCtlColors $mui.InstFilesPage.Text ${SE_TEXT} ${SE_BG}
    SendMessage $mui.InstFilesPage.Text ${WM_SETFONT} $hSeppiaFont 1
    SetCtlColors $mui.InstFilesPage.Log ${SE_TEXT} ${SE_EDITBG}
    SendMessage $mui.InstFilesPage.ProgressBar 0x409 0 0xF97316
  ${EndIf}
FunctionEnd

; Installer pages, must be ordered as they appear
; 1. Welcome Page — custom dark page: the MUI welcome page renders its
; opaque text controls OVER the sidebar bitmap (positions shift with title
; length/DPI), so the page is rebuilt with full layout control.
Var SidebarImage
Var SidebarImageHandle
Var hWelcomeFont

Function WelcomePageCreate
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  ; full-page dialog (1044) - no header band on the welcome page
  nsDialogs::Create 1044
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}

  File /oname=$PLUGINSDIR\seppia-sidebar.bmp "..\..\..\..\..\installer\assets\nsis-sidebar.bmp"
  nsDialogs::CreateControl STATIC "${DEFAULT_STYLES}|${SS_BITMAP}" "" 0 0 109u 193u ""
  Pop $SidebarImage
  ${NSD_SetImage} $SidebarImage $PLUGINSDIR\seppia-sidebar.bmp $SidebarImageHandle

  CreateFont $hWelcomeFont "Bahnschrift" 12
  ${NSD_CreateLabel} 121u 24u 195u 26u "$(SE_WELCOME_TITLE)"
  Pop $0
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hWelcomeFont 1

  ${NSD_CreateLabel} 121u 52u 195u 16u "$(SE_WELCOME_SUB)"
  Pop $0
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  ${NSD_CreateLabel} 121u 76u 195u 100u "$(SE_WELCOME_BODY)"
  Pop $0
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  nsDialogs::Show
FunctionEnd

Page custom WelcomePageCreate

; 2. License Page — custom dark page (the stock MUI_PAGE_LICENSE renders a
; white RichEdit that clashes with the dark theme). Full text loaded from the
; license file into a dark EDIT; an accept checkbox gates the Next button.
!if "${LICENSE}" != ""
  Page custom LicensePageCreate LicensePageLeave
!endif

; 2.5. Third-party credits page (Seppia custom): lists every GitHub project
; this project uses or references. Raw `Page custom` is not an MUI page, so it
; must NOT define MUI_PAGE_CUSTOMFUNCTION_PRE (it would leak into the next MUI
; page and abort makensis with "already defined"). Skip passive mode inside
; the create function instead.
Page custom SeppiaCreditsPage

Var CreditsEdit

Function SeppiaCreditsPage
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(SE_CREDITS_TITLE)" "$(SE_CREDITS_SUBTITLE)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ; dark page background (see LicensePageCreate)
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}

  ${NSD_CreateLabel} 0 0 100% 14u "$(SE_CREDITS_LABEL)"
  Pop $0
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  nsDialogs::CreateControl EDIT "${DEFAULT_STYLES}|${WS_TABSTOP}|${WS_VSCROLL}|${ES_MULTILINE}" "${WS_EX_WINDOWEDGE}" 0 16u 100% 118u ""
  Pop $CreditsEdit
  SetCtlColors $CreditsEdit ${SE_TEXT} ${SE_EDITBG}
  CreateFont $hCreditsFont "Bahnschrift" 8
  SendMessage $CreditsEdit ${WM_SETFONT} $hCreditsFont 1

  File /oname=$PLUGINSDIR\seppia-credits-zh.txt "..\..\..\..\..\installer\assets\credits-zh.txt"
  File /oname=$PLUGINSDIR\seppia-credits-en.txt "..\..\..\..\..\installer\assets\credits-en.txt"
  ${If} $LANGUAGE == ${SE_LANG_ZH}
    StrCpy $R9 "$PLUGINSDIR\seppia-credits-zh.txt"
  ${Else}
    StrCpy $R9 "$PLUGINSDIR\seppia-credits-en.txt"
  ${EndIf}
  FileOpen $4 "$R9" r
  ${If} $4 != ""
    ClearErrors
    ${Do}
      FileRead $4 $0
      ${IfThen} ${Errors} ${|} ${ExitDo} ${|}
      SendMessage $CreditsEdit ${EM_REPLACESEL} 1 "STR:$0"
    ${Loop}
    FileClose $4
  ${EndIf}
  SendMessage $CreditsEdit ${EM_SETREADONLY} 1 0
  SendMessage $CreditsEdit ${EM_SETSEL} 0 0

  ; header texts (custom pages do not run MUI_PAGE_CUSTOMFUNCTION_SHOW)
  GetDlgItem $0 $HWNDPARENT 1037
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1
  GetDlgItem $0 $HWNDPARENT 1038
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  nsDialogs::Show
FunctionEnd

; 3. Install mode (if it is set to `both`)
!if "${INSTALLMODE}" == "both"
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MULTIUSER_PAGE_INSTALLMODE
!endif

; 4. Custom page to ask user if he wants to reinstall/uninstall
;    only if a previous installation was detected
!include "pages\reinstall.nsh"
Page custom PageReinstall PageLeaveReinstall

; 5. Choose install directory page — custom dark page (the stock MUI directory
; page is a resource dialog whose statics stay white under any MUI define).
Var DirEdit
Var DirBrowse

Function DirPageCreate
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(SE_DIR_TITLE)" "$(SE_DIR_SUBTITLE)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ; dark page background (see LicensePageCreate)
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}

  ${NSD_CreateLabel} 0 0 100% 14u "$(SE_DIR_LABEL)"
  Pop $0
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  ${NSD_CreateText} 0 16u 85% 13u "$INSTDIR"
  Pop $DirEdit
  SetCtlColors $DirEdit ${SE_TEXT} ${SE_EDITBG}
  SendMessage $DirEdit ${WM_SETFONT} $hSeppiaFont 1

  ${NSD_CreateBrowseButton} 88% 16u 12% 13u "$(SE_DIR_BROWSE)"
  Pop $DirBrowse
  ${NSD_OnClick} $DirBrowse DirBrowseClick

  ${NSD_CreateLabel} 0 32u 100% 12u "$(SE_DIR_HINT)"
  Pop $0
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  GetDlgItem $0 $HWNDPARENT 1037
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1
  GetDlgItem $0 $HWNDPARENT 1038
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  nsDialogs::Show
FunctionEnd

Function DirBrowseClick
  ${NSD_GetText} $DirEdit $0
  nsDialogs::SelectFolderDialog "$(SE_DIR_BROWSE_TITLE)" $0
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $DirEdit $0
  ${EndIf}
FunctionEnd

Function DirPageLeave
  ${NSD_GetText} $DirEdit $0
  ${If} $0 != ""
    StrCpy $INSTDIR $0
  ${EndIf}
  StrCpy $0 $INSTDIR "" -1
  ${If} $0 == "\"
    StrCpy $INSTDIR $INSTDIR -1
  ${EndIf}
FunctionEnd

Page custom DirPageCreate DirPageLeave

; 6. Start menu shortcut page
!if "${STARTMENUFOLDER}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW onPageShow
  !define MUI_STARTMENUPAGE_DEFAULTFOLDER "${STARTMENUFOLDER}"
!else
  !define MUI_PAGE_CUSTOMFUNCTION_PRE Skip
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW onPageShow
!endif
!insertmacro MUI_PAGE_STARTMENU Application $AppStartMenuFolder

; 7. Installation page
!define MUI_PAGE_CUSTOMFUNCTION_SHOW onPageShow
!insertmacro MUI_PAGE_INSTFILES

; 8. Finish page — custom dark page (same sidebar-overlap reason as welcome).
Var FinishCreateShortcut
Var FinishRunApp

Function FinishPageCreate
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(SE_FINISH_TITLE)" "$(SE_FINISH_SUB)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}

  ; header band only - no sidebar bitmap on the finish page
  ${NSD_CreateLabel} 0 10u 100% 14u "$(SE_FINISH_BODY)"
  Pop $0
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  ; system-look checkboxes (light text would vanish on the light face)
  ${NSD_CreateCheckbox} 0 50u 100% 12u "$(SE_FINISH_DESKTOP)"
  Pop $FinishCreateShortcut
  SendMessage $FinishCreateShortcut ${WM_SETFONT} $hSeppiaFont 1

  ${NSD_CreateCheckbox} 0 66u 100% 12u "$(SE_FINISH_RUN)"
  Pop $FinishRunApp
  ${NSD_Check} $FinishRunApp
  SendMessage $FinishRunApp ${WM_SETFONT} $hSeppiaFont 1

  GetDlgItem $0 $HWNDPARENT 1037
  SetCtlColors $0 ${SE_TEXT} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1
  GetDlgItem $0 $HWNDPARENT 1038
  SetCtlColors $0 ${SE_MUTED} ${SE_BG}
  SendMessage $0 ${WM_SETFONT} $hSeppiaFont 1

  nsDialogs::Show
FunctionEnd

Function FinishPageLeave
  ${NSD_GetState} $FinishCreateShortcut $0
  ${If} $0 == ${BST_CHECKED}
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}
  ${NSD_GetState} $FinishRunApp $0
  ${If} $0 == ${BST_CHECKED}
    Call RunMainBinary
  ${EndIf}
FunctionEnd

Page custom FinishPageCreate FinishPageLeave

Function RunMainBinary
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
FunctionEnd

; Uninstaller Pages
; 1. Confirm uninstall page
!include "pages\uninstall-confirm.nsh"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
!insertmacro MUI_UNPAGE_CONFIRM

; 2. Uninstalling Page
!insertmacro MUI_UNPAGE_INSTFILES

;Languages
; PageReinstall reads the misspelled `choowHowToInstall` as a fallback, and makensis warns
; about a language string that is read but never set, so default it to an empty string for
; every language. This runs before the language files are included, so a custom language
; file that only defines the old spelling overrides the default and the fallback shows its
; text. `0` as the language id means the language inserted right above.
; TODO: remove the `choowHowToInstall` fallback in a future major version
{{#each languages}}
!insertmacro MUI_LANGUAGE "{{this}}"
LangString choowHowToInstall 0 ""
{{/each}}
!insertmacro MUI_RESERVEFILE_LANGDLL
{{#each language_files}}
  !include "{{this}}"
{{/each}}

; ---- Seppia bilingual strings (zh-CN default / en fallback) ----
LangString SE_LICENSE_TITLE ${LANG_SIMPCHINESE} "软件许可协议"
LangString SE_LICENSE_TITLE ${LANG_ENGLISH} "License Agreement"
LangString SE_LICENSE_SUBTITLE ${LANG_SIMPCHINESE} "CC BY-NC-SA 4.0 · 署名—非商业性使用—相同方式共享"
LangString SE_LICENSE_SUBTITLE ${LANG_ENGLISH} "CC BY-NC-SA 4.0 · Attribution-NonCommercial-ShareAlike"
LangString SE_LICENSE_ACCEPT ${LANG_SIMPCHINESE} "我接受本许可协议，继续安装"
LangString SE_LICENSE_ACCEPT ${LANG_ENGLISH} "I accept the terms of the license agreement"
LangString SE_LICENSE_REFUSE ${LANG_SIMPCHINESE} "请先接受许可协议。"
LangString SE_LICENSE_REFUSE ${LANG_ENGLISH} "You must accept the license agreement to continue."
LangString SE_CREDITS_TITLE ${LANG_SIMPCHINESE} "第三方开源组件"
LangString SE_CREDITS_TITLE ${LANG_ENGLISH} "Open Source Components"
LangString SE_CREDITS_SUBTITLE ${LANG_SIMPCHINESE} "本项目使用与引用的 GitHub 项目（各保留其许可证）"
LangString SE_CREDITS_SUBTITLE ${LANG_ENGLISH} "GitHub projects used and referenced by this application (each keeps its own license)"
LangString SE_CREDITS_LABEL ${LANG_SIMPCHINESE} "本软件基于以下开源项目构建（框内可滚动查看全部）："
LangString SE_CREDITS_LABEL ${LANG_ENGLISH} "This software is built on the following open-source projects (scroll to see all):"
LangString SE_DIR_TITLE ${LANG_SIMPCHINESE} "选择安装位置"
LangString SE_DIR_TITLE ${LANG_ENGLISH} "Choose Install Location"
LangString SE_DIR_SUBTITLE ${LANG_SIMPCHINESE} "选择 Seppia 的安装文件夹"
LangString SE_DIR_SUBTITLE ${LANG_ENGLISH} "Choose the folder in which to install Seppia"
LangString SE_DIR_LABEL ${LANG_SIMPCHINESE} "安装目录："
LangString SE_DIR_LABEL ${LANG_ENGLISH} "Install folder:"
LangString SE_DIR_BROWSE ${LANG_SIMPCHINESE} "浏览..."
LangString SE_DIR_BROWSE ${LANG_ENGLISH} "Browse..."
LangString SE_DIR_BROWSE_TITLE ${LANG_SIMPCHINESE} "选择安装目录"
LangString SE_DIR_BROWSE_TITLE ${LANG_ENGLISH} "Choose Install Folder"
LangString SE_DIR_HINT ${LANG_SIMPCHINESE} "Seppia 与引擎将部署于所选目录（需预留模型与运行库空间）"
LangString SE_DIR_HINT ${LANG_ENGLISH} "Seppia and its engine will be installed in the selected folder (leave room for models and runtimes)"
LangString SE_WELCOME_TITLE ${LANG_SIMPCHINESE} "欢迎使用 Seppia-win-desktop 安装程序"
LangString SE_WELCOME_TITLE ${LANG_ENGLISH} "Welcome to the Seppia-win-desktop Setup Wizard"
LangString SE_WELCOME_SUB ${LANG_SIMPCHINESE} "本地 Seppia 推理引擎的桌面启动器 · v0.1b (Beta)"
LangString SE_WELCOME_SUB ${LANG_ENGLISH} "Desktop launcher for the local Seppia engine · v0.1b (Beta)"
LangString SE_WELCOME_BODY ${LANG_SIMPCHINESE} "本程序将引导你完成 Seppia-win-desktop 的安装。$\r$\n$\r$\n点击 [下一步] 继续。"
LangString SE_WELCOME_BODY ${LANG_ENGLISH} "This wizard will guide you through the installation of Seppia-win-desktop.$\r$\n$\r$\nClick Next to continue."
LangString SE_FINISH_TITLE ${LANG_SIMPCHINESE} "安装完成"
LangString SE_FINISH_TITLE ${LANG_ENGLISH} "Installation Complete"
LangString SE_FINISH_SUB ${LANG_SIMPCHINESE} "Seppia-win-desktop 已成功安装到你的计算机"
LangString SE_FINISH_SUB ${LANG_ENGLISH} "Seppia-win-desktop has been installed on your computer"
LangString SE_FINISH_BODY ${LANG_SIMPCHINESE} "安装向导已结束。选择以下选项后点击 [完成] 退出。"
LangString SE_FINISH_BODY ${LANG_ENGLISH} "The setup wizard is finished. Choose the options below and click Finish to exit."
LangString SE_FINISH_DESKTOP ${LANG_SIMPCHINESE} "创建桌面快捷方式"
LangString SE_FINISH_DESKTOP ${LANG_ENGLISH} "Create a desktop shortcut"
LangString SE_FINISH_RUN ${LANG_SIMPCHINESE} "运行 Seppia-win-desktop"
LangString SE_FINISH_RUN ${LANG_ENGLISH} "Run Seppia-win-desktop"

Function .onInit
  ${GetParameters} $InstallerArgs

  ; ---- auto-detect installer language from the OS UI language ----
  ; zh-CN 2052 / zh-TW 1028 / zh-HK 3076 / zh-SG 4100 -> Simplified Chinese,
  ; everything else -> English. /LANG=zh or /LANG=en overrides.
  System::Call 'kernel32::GetUserDefaultUILanguage() i.r9'
  ${If} $9 = 2052
  ${OrIf} $9 = 1028
  ${OrIf} $9 = 3076
  ${OrIf} $9 = 4100
    StrCpy $LANGUAGE ${SE_LANG_ZH}
  ${Else}
    StrCpy $LANGUAGE ${SE_LANG_EN}
  ${EndIf}
  ${GetOptions} $InstallerArgs "/LANG=" $R9
  ${IfNot} ${Errors}
    ${If} $R9 == "en"
      StrCpy $LANGUAGE ${SE_LANG_EN}
    ${ElseIf} $R9 == "zh"
      StrCpy $LANGUAGE ${SE_LANG_ZH}
    ${EndIf}
  ${EndIf}

  ${GetOptions} $InstallerArgs "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/NS" $NoShortcutMode
  ${IfNot} ${Errors}
    StrCpy $NoShortcutMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  !if "${DISPLAYLANGUAGESELECTOR}" == "true"
    !insertmacro MUI_LANGDLL_DISPLAY
  !endif

  !insertmacro SetContext

  ${If} $INSTDIR != "${PLACEHOLDER_INSTALL_DIR}"
    ; Remember the install dir passed with `/D=`,
    ; `MULTIUSER_INIT` overwrites $INSTDIR when install mode is `both`
    StrCpy $CmdLineInstallDir $INSTDIR
  ${Else}
    ; Set default install location
    !if "${INSTALLMODE}" == "perMachine"
      ${If} ${RunningX64}
        !if "${ARCH}" == "x64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${PRODUCTNAME}"
        !else if "${ARCH}" == "arm64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${PRODUCTNAME}"
        !else
          StrCpy $INSTDIR "$PROGRAMFILES32\${PRODUCTNAME}"
        !endif
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\${PRODUCTNAME}"
      ${EndIf}
    !else if "${INSTALLMODE}" == "currentUser"
      StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"
    !endif

    Call RestorePreviousInstallLocation
  ${EndIf}


  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_INIT
  !endif

  ; Abort downgrades if they are disabled, in the modes that skip the reinstall page choice:
  ; silent, passive and update
  !if "${ALLOWDOWNGRADES}" == "false"
  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    ; Compare with the same installation the reinstall page would: a WiX one first
    Call FindWixInstall
    ${If} $WixSearchResult != ""
      ReadRegStr $ExistingVersion HKLM "$WixSearchResult" "DisplayVersion"
    ${Else}
      ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${EndIf}
    nsis_tauri_utils::SemverCompare "${VERSION}" $ExistingVersion
    Pop $VersionCompareResult
    ; If downgrading
    ${If} $VersionCompareResult = -1
      ${If} ${Silent}
        !insertmacro WriteErrorToConsole "$(silentDowngrades)"
      ${Else}
        MessageBox MB_ICONSTOP "$(silentDowngrades)"
      ${EndIf}
      Abort
    ${EndIf}
  ${EndIf}
  !endif
FunctionEnd

; Sections run in the order they are declared,
; so this has to stay above `Section Install`
!include "webview2.nsh"

; Size of the installation in KB and the amount of files and directories
; it contains, only the size is used but `${GetSize}` needs all three
Var InstalledSize
Var InstalledFileCount
Var InstalledDirCount

Section Install
  SetOutPath $INSTDIR

  !ifmacrodef NSIS_HOOK_PREINSTALL
    !insertmacro NSIS_HOOK_PREINSTALL
  !endif

  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

  ; Copy main executable
  File "${MAINBINARYSRCPATH}"

  ; Bundled aria2c download backend (the launcher looks for it in
  ; engine\aria2c.exe first) + GPL compliance files
  CreateDirectory "$INSTDIR\engine"
  SetOutPath "$INSTDIR\engine"
  File "..\..\..\..\..\installer\assets\aria2c.exe"
  File "..\..\..\..\..\installer\assets\gpl-2.0.txt"
  File "..\..\..\..\..\installer\assets\aria2-notice.txt"
  SetOutPath $INSTDIR

  ; Copy resources
  {{#each resources_dirs}}
    CreateDirectory "$INSTDIR\\{{this}}"
  {{/each}}
  {{#each resources}}
    File /a "/oname={{this.[1]}}" "{{no-escape @key}}"
  {{/each}}

  ; Copy external binaries
  {{#each binaries}}
    File /a "/oname={{this}}" "{{no-escape @key}}"
  {{/each}}

  ; Create file associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      {{#with (association-description association.description ext) as |description| ~}}
         !insertmacro APP_ASSOCIATE "{{ext}}" "{{or association.name ext}}" "{{description}}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0" "Open with ${PRODUCTNAME}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      {{/with}}
    {{/each}}
  {{/each}}

  ; Register deep links
  {{#each deep_link_protocols as |protocol| ~}}
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "URL Protocol" ""
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "" "URL:${BUNDLEID} protocol"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
  {{/each}}

  ; Create uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Save $INSTDIR in registry for future installations
  WriteRegStr SHCTX "${MANUPRODUCTKEY}" "" $INSTDIR

  !if "${INSTALLMODE}" == "both"
    ; Save install mode to be selected by default for the next installation such as updating
    ; or when uninstalling
    WriteRegStr SHCTX "${UNINSTKEY}" $MultiUser.InstallMode 1
  !endif

  ; Remove old main binary if it doesn't match new main binary name
  ReadRegStr $OldMainBinaryName SHCTX "${UNINSTKEY}" "MainBinaryName"
  ${If} $OldMainBinaryName != ""
  ${AndIf} $OldMainBinaryName != "${MAINBINARYNAME}.exe"
    Delete "$INSTDIR\$OldMainBinaryName"
  ${EndIf}

  ; Save current MAINBINARYNAME for future updates
  WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"

  ; Registry information for add/remove programs
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "${MANUFACTURER}"
  WriteRegStr SHCTX "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoModify" "1"
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoRepair" "1"

  ${GetSize} "$INSTDIR" "/M=uninstall.exe /S=0K /G=0" $InstalledSize $InstalledFileCount $InstalledDirCount
  IntOp $InstalledSize $InstalledSize + ${ESTIMATEDSIZE}
  IntFmt $InstalledSize "0x%08X" $InstalledSize
  WriteRegDWORD SHCTX "${UNINSTKEY}" "EstimatedSize" "$InstalledSize"

  !if "${HOMEPAGE}" != ""
    WriteRegStr SHCTX "${UNINSTKEY}" "URLInfoAbout" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "URLUpdateInfo" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "HelpLink" "${HOMEPAGE}"
  !endif

  ; Create start menu shortcut
  !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
    Call CreateOrUpdateStartMenuShortcut
  !insertmacro MUI_STARTMENU_WRITE_END

  ; Create desktop shortcut for silent and passive installers
  ; because finish page will be skipped
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTINSTALL
    !insertmacro NSIS_HOOK_POSTINSTALL
  !endif

  ; Auto close this page for passive mode
  ${If} $PassiveMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

; Arguments passed with the `/ARGS` flag,
; forwarded to the app when it is started by the installer
Var LaunchArgs

Function .onInstSuccess
  ; Check for `/R` flag only in silent and passive installers because
  ; GUI installer has a toggle for the user to (re)start the app
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    ${GetParameters} $InstallerArgs
    ${GetOptions} $InstallerArgs "/R" $LaunchArgs
    ${IfNot} ${Errors}
      ${GetOptions} $InstallerArgs "/ARGS" $LaunchArgs
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "$LaunchArgs"
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.onInit
  !insertmacro SetContext

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_UNINIT
  !endif

  !insertmacro MUI_UNGETLANGUAGE

  ${un.GetParameters} $InstallerArgs
  ${GetOptions} $InstallerArgs "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  ; Delete app data without user interaction (e.g. in silent or passive mode),
  ; also pre-checks the `Delete app data` check box in interactive mode
  ${GetOptions} $InstallerArgs "/DELETEAPPDATA" $DeleteAppDataCheckboxState
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}
FunctionEnd

{{#if deep_link_protocols}}
; Command a deep link protocol is registered to open,
; used to check whether the protocol belongs to this app
Var DeepLinkCommand
{{/if}}

Section Uninstall

  !ifmacrodef NSIS_HOOK_PREUNINSTALL
    !insertmacro NSIS_HOOK_PREUNINSTALL
  !endif

  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

  ; Delete the app directory and its content from disk
  ; Copy main executable
  Delete "$INSTDIR\${MAINBINARYNAME}.exe"

  ; Delete bundled aria2c + license files
  Delete "$INSTDIR\engine\aria2c.exe"
  Delete "$INSTDIR\engine\gpl-2.0.txt"
  Delete "$INSTDIR\engine\aria2-notice.txt"
  ; remove the whole engine + cache trees, but KEEP models\ (user data)
  RMDir /r "$INSTDIR\engine"
  RMDir /r "$INSTDIR\cache"
  Delete "$INSTDIR\config.json"

  ; Delete resources
  {{#each resources}}
    Delete "$INSTDIR\\{{this.[1]}}"
  {{/each}}

  ; Delete external binaries
  {{#each binaries}}
    Delete "$INSTDIR\\{{this}}"
  {{/each}}

  ; Delete app associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      !insertmacro APP_UNASSOCIATE "{{ext}}" "{{or association.name ext}}"
    {{/each}}
  {{/each}}

  ; Delete deep links
  {{#each deep_link_protocols as |protocol| ~}}
    ReadRegStr $DeepLinkCommand SHCTX "Software\Classes\\{{protocol}}\shell\open\command" ""
    ${If} $DeepLinkCommand == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      DeleteRegKey SHCTX "Software\Classes\\{{protocol}}"
    ${EndIf}
  {{/each}}


  ; Delete uninstaller
  Delete "$INSTDIR\uninstall.exe"

  {{#each resources_ancestors}}
  RMDir /REBOOTOK "$INSTDIR\\{{this}}"
  {{/each}}
  RMDir "$INSTDIR"

  ; Remove shortcuts if not updating
  ${If} $UpdateMode <> 1
    !insertmacro DeleteAppUserModelId

    ; Remove start menu shortcut
    !insertmacro MUI_STARTMENU_GETFOLDER Application $AppStartMenuFolder
    !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      RMDir "$SMPROGRAMS\$AppStartMenuFolder"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    ${EndIf}

    ; Remove desktop shortcuts
    !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
      Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
  ${EndIf}

  ; Remove registry information for add/remove programs
  !if "${INSTALLMODE}" == "both"
    DeleteRegKey SHCTX "${UNINSTKEY}"
  !else if "${INSTALLMODE}" == "perMachine"
    DeleteRegKey HKLM "${UNINSTKEY}"
  !else
    DeleteRegKey HKCU "${UNINSTKEY}"
  !endif

  ; Removes the Autostart entry for ${PRODUCTNAME} from the HKCU Run key if it exists.
  ; This ensures the program does not launch automatically after uninstallation if it exists.
  ; If it doesn't exist, it does nothing.
  ; We do this when not updating (to preserve the registry value on updates)
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
  ${EndIf}

  ; Delete app data if the checkbox is selected
  ; and if not updating
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    ; Clear the install location $INSTDIR from registry
    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${MANUKEY}"

    ; Clear the install language from registry
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"
    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"

    SetShellVarContext current
    RmDir /r "$APPDATA\${BUNDLEID}"
    RmDir /r "$LOCALAPPDATA\${BUNDLEID}"
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTUNINSTALL
    !insertmacro NSIS_HOOK_POSTUNINSTALL
  !endif

  ; Auto close if passive mode or updating
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

!if "${INSTALLMODE}" == "both"
Function SetMultiUserInstallLocation
  ; MultiUser defaults to the installer's Program Files folder. Use the app's
  ; architecture when a native x64 installer contains a 32-bit application.
  !if "${ARCH}" == "x86"
    ${If} $MultiUser.InstallMode == "AllUsers"
      StrCpy $INSTDIR "$PROGRAMFILES32\${PRODUCTNAME}"
    ${EndIf}
  !endif

  Call RestorePreviousInstallLocation
FunctionEnd
!endif

Function RestorePreviousInstallLocation
  ; Install dir passed with `/D=` takes precedence
  ${If} $CmdLineInstallDir != ""
    StrCpy $INSTDIR $CmdLineInstallDir
    Return
  ${EndIf}

  Call GetPreviousInstallLocation
  StrCmp $PreviousInstallDir "" +2 0
    StrCpy $INSTDIR $PreviousInstallDir
FunctionEnd

Function GetPreviousInstallLocation
  ; The registered uninstaller path does not depend on the publisher, which may
  ; have changed since the previous installation. Strip its surrounding quotes.
  ReadRegStr $PreviousInstallDir SHCTX "${UNINSTKEY}" "UninstallString"
  StrCpy $PreviousInstallDir $PreviousInstallDir -1 1
  ${GetParent} $PreviousInstallDir $PreviousInstallDir
FunctionEnd

Function Skip
  Abort
FunctionEnd

Function SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd
Function un.SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd
