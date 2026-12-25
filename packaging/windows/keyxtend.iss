; KeyXtend's installer (ADR-0012, ADR-0116), per PC in Program Files, in English, French and Arabic.
; `cargo xtask dist windows` builds it with ISCC and takes in first the file it makes: every name and value below as a
; define, the languages with their agreement and the Settings entry's name, and one line per installed file.

#define SetupMutexes SetupMutex + ListSep + "Global\" + SetupMutex
#define Home "{autopf}\" + Product

[Setup]
AppId={#AppId}
AppName={#Product}
AppVersion={#Version}
AppVerName={#Product} {#Version}
AppPublisher={#Maker}
AppPublisherURL={#MakerUrl}
AppSupportURL={#Website}
AppUpdatesURL={#Website}
VersionInfoVersion={#VersionNumbers}
VersionInfoProductVersion={#VersionNumbers}
VersionInfoProductTextVersion={#Version}
UninstallDisplayName={#Product}
UninstallDisplayIcon={app}\{#Program}
DefaultDirName={#Home}
PrivilegesRequired=admin
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
MinVersion={#MinWindows}
SetupMutex={#SetupMutexes}
; Pages: language, welcome, agreement, start at sign-in, full powers, install, done.
ShowLanguageDialog=yes
DisableWelcomePage=no
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
; A copy the code cannot reach, such as another session's, is closed through Windows' Restart Manager, which asks.
CloseApplications=yes
RestartApplications=no
WizardStyle=modern dynamic
; Bigger than Inno's own size, for one finger; the code makes the buttons and rows bigger too.
WizardSizePercent={#WizardSize}
SetupIconFile={#SetupIcon}
WizardImageFile={#SideImage}
WizardSmallImageFile={#SmallImages}
Compression={#Compression}
SolidCompression=yes

[Tasks]
Name: "{#SignInTask}"; Description: "{cm:SignIn}"

[Icons]
Name: "{autoprograms}\{#Product}"; Filename: "{app}\{#Program}"
Name: "{autoprograms}\{cm:SettingsName}"; Filename: "{app}\{#Program}"; Parameters: "{#SettingsFlag}"; IconFilename: "{app}\{#Program}"; IconIndex: {#SettingsIcon}; AppUserModelID: "{#SettingsId}"

[Registry]
Root: HKLM; Subkey: "{#RunKey}"; ValueType: string; ValueName: "{#RunValue}"; ValueData: {#RunData}; Tasks: {#SignInTask}; Flags: uninsdeletevalue

[Run]
; Started through the shell, which a program with uiAccess needs, and as the person who started the installer; opened as
; administrator, the code takes the tick off and has Explorer start it.
Filename: "{app}\{#Program}"; Description: "{cm:StartNow}"; Flags: postinstall nowait shellexec runasoriginaluser skipifsilent

[UninstallDelete]
; A copy the helper left when a stop came between its writing and its move.
Type: files; Name: "{app}\{#HelperCopy}"

[Code]
#include "code\common.iss"
#include "code\place.iss"
#include "code\start.iss"
#include "code\layout.iss"
#include "code\pages.iss"
#include "code\running.iss"
#include "code\helper.iss"
#include "code\person.iss"
#include "code\events.iss"
