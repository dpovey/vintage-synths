; The Windows installer, for Inno Setup. windows.sh runs it, in the folder with the built files and the lists it includes.
[Setup]
; never change this: it is how Windows knows that a new version replaces an old one
AppId=dev.dpvy.vintage-synths
AppName=Vintage Synths
AppVersion={#Version}
AppVerName=Vintage Synths {#Version}
AppPublisher=Dpvy
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Vintage Synths
DisableProgramGroupPage=yes
DisableDirPage=yes
; asks: for everyone, or only for me
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile=LICENSE.txt
InfoBeforeFile=before.txt
; it asks to close music software that has one of these open
CloseApplicationsFilter=*.exe,*.dll,*.vst3,*.clap
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\Vintage Synths.exe
WizardStyle=modern
SolidCompression=yes
Compression=lzma2/ultra64
; the plug-ins have most of their code in common
LZMADictionarySize=131072
#ifdef Signed
; signs the uninstaller, then the installer. windows-package.sh says how
SignTool=certificate
SignedUninstaller=yes
#endif

[Messages]
; at the foot of every page
BeveledLabel=VST is a registered trademark of Steinberg Media Technologies GmbH.

[Types]
Name: full; Description: "Everything"
Name: custom; Description: "Choose"; Flags: iscustom

[Components]
Name: app; Description: "Vintage Synths, the app: plays the synths without other music software"; Types: full
#ifdef Board
Name: board; Description: "Vintage Pedalboard, the app for a guitar: plays it through the effects. Needs an audio interface"; Types: full
#endif
Name: synths; Description: "Synths"; Types: full
#include "components.iss"

[Files]
Source: "Vintage Synths.exe"; DestDir: "{app}"; Components: app; Flags: ignoreversion
#ifdef Board
Source: "Vintage Pedalboard.exe"; DestDir: "{app}"; Components: board; Flags: ignoreversion
#endif
Source: "Licences.txt"; DestDir: "{app}"; Flags: ignoreversion
#include "files.iss"

; an old CLAP would be opened in place of the newer VST3
[InstallDelete]
#include "old.iss"
Type: dirifempty; Name: "{autocf}\CLAP"

[Icons]
Name: "{autoprograms}\Vintage Synths"; Filename: "{app}\Vintage Synths.exe"; Components: app
#ifdef Board
Name: "{autoprograms}\Vintage Pedalboard"; Filename: "{app}\Vintage Pedalboard.exe"; Components: board
#endif
