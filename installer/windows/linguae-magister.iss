; ============================================================================
; Linguae Magister — Script Inno Setup 6 (Windows x86_64)
; ============================================================================
; Garanties de sécurité pour les mises à jour :
; 1. AppId fixe : toute nouvelle version met à jour proprement l'exécutable sur place.
; 2. Installation par défaut en espace utilisateur (%LOCALAPPDATA%\Programs\LinguaeMagister) :
;    aucun droit Administrateur requis, compatible avec les mises à jour assistées (/SILENT).
; 3. Séparation totale des données : la base SQLite (%APPDATA%\LinguaeMagister\database.db),
;    les textes importés, la clé API (.env.local) et la progression Leitner ne sont JAMAIS
;    écrasés ni modifiés par l'installateur, et sont conservés par défaut à la désinstallation.
; ============================================================================

#ifndef MyAppVersion
  #define MyAppVersion "0.2.0"
#endif

#define MyAppName "Linguae Magister"
#define MyAppExeName "linguae-magister.exe"
#define MyAppPublisher "LinguaeMagister Contributors"
#define MyAppURL "https://github.com/Lambbou/LinguaeMagister"

[Setup]
AppId={{8F4E2B1A-5C9D-4E7A-9B3C-1D2E3F4A5B6C}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} v{#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\LinguaeMagister
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=yes
OutputDir=..\..\dist
OutputBaseFilename=LinguaeMagister-Setup-v{#MyAppVersion}-x86_64

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  UserDataDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    UserDataDir := ExpandConstant('{userappdata}\LinguaeMagister');
    if DirExists(UserDataDir) and (not UninstallSilent) then
    begin
      if MsgBox(
        'Voulez-vous également supprimer vos données personnelles Linguae Magister (textes importés, gloses, progression Leitner et sauvegardes) situées dans :' + #13#10 +
        UserDataDir + ' ?' + #13#10 + #13#10 +
        'Choisissez « Non » (recommandé) si vous prévoyez de réinstaller ou mettre à jour l''application.',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2
      ) = IDYES then
      begin
        DelTree(UserDataDir, True, True, True);
      end;
    end;
  end;
end;
