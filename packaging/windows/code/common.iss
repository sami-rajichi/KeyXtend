// What every step shares: the made file's names and values, the state the pages and steps keep, and small helpers.

const
  ProgramFile = '{#Program}';
  ProgramSha256 = '{#ProgramSha256}';
  // The room the installed files take, measured on the stage, in MB as Windows shows sizes.
  InstallMb = '{#InstallMb}';
  HelperFile = '{#Helper}';
  QuitFlag = '{#QuitFlag}';
  QuitCalls = {#QuitCalls};
  RunningMutex = '{#Mutex}';
  SetupMutexes = '{#SetupMutexes}';
  RunKey = '{#RunKey}';
  RunValue = '{#RunValue}';
  MarksKey = '{#MarksKey}';
  SignInTask = '{#SignInTask}';
  FullPowersSwitch = '{#FullPowers}';
  SignSwitch = '{#SignSwitch}';
  RemoveSwitch = '{#RemoveSwitch}';
  HelperTries = {#HelperTries};
  HelperWaitMs = {#HelperWaitMs};
  CodeDone = {#CodeDone};
  CodeInUse = {#CodeInUse};
  CodeNotStarted = {#CodeNotStarted};
  // Each helper code with its message, as `code:message` pairs in a list.
  Reasons = '{#Reasons}';
  ListSep = '{#ListSep}';
  PairSep = '{#PairSep}';
  MediaDlls = '{#MediaDlls}';
  DataDir = '{#DataDir}';
  SessionsKey = '{#SessionsKey}';
  SessionUser = '{#SessionUser}';
  ProfilesKey = '{#ProfilesKey}';
  ProfileValue = '{#ProfileValue}';
  LocalData = '{#LocalData}';
  PersonKey = '{#PersonKey}';
  PersonData = '{#PersonData}';
  UninstallKey = '{#UninstallKey}';
  InstallFolder = '{#InstallFolder}';
  InstalledVersion = '{#InstalledVersion}';
  AgreementUrl = '{#AgreementUrl}';
  AgreementExt = '{#AgreementExt}';
  ButtonWidth = {#ButtonWidth};
  ButtonHeight = {#ButtonHeight};
  RowHeight = {#RowHeight};
  // The last install's full powers answer, kept with Inno's own data.
  FullName = 'FullPowers';
  FullYes = 'yes';
  FullNo = 'no';
  // What an unexpanded folder holds, and what climbs out of one.
  EnvMark = '%';
  UpMark = '..';
  // Windows' own numbers: no session, the right to wait on a mutex, and the error of a right refused.
  NoSession = $FFFFFFFF;
  SYNCHRONIZE = $00100000;
  ERROR_ACCESS_DENIED = 5;

var
  FullPage: TInputOptionWizardPage;
  // The full powers page's last line: where KeyXtend goes and the room it needs.
  WhereLabel: TNewStaticText;
  AgreementButton: TNewButton;
  // A copy was running when the install began, so a silent update starts it again.
  WasRunning: Boolean;
  // The last install's full powers answer, read once before anything changes it.
  StoredFull: Boolean;
  // KeyXtend was installed when this install began, so a certificate of its may be on the PC.
  WasHere: Boolean;

function GetCurrentProcessId: DWORD;
  external 'GetCurrentProcessId@kernel32.dll stdcall';
function ProcessIdToSessionId(ProcessId: DWORD; var SessionId: DWORD): BOOL;
  external 'ProcessIdToSessionId@kernel32.dll stdcall';
function OpenMutexW(Access: DWORD; Inherit: BOOL; Name: String): THandle;
  external 'OpenMutexW@kernel32.dll stdcall';
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';

// The path of `Name` in the install folder.
function AppFile(const Name: String): String;
begin
  Result := ExpandConstant('{app}\') + Name;
end;

// True when the command line holds `Switch`, in any letter case.
function HasSwitch(const Switch: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Switch) = 0 then
      Result := True;
end;

// Shows a message with `Instruction` and `Text`, which a silent run skips; Inno's log keeps only the text by itself.
procedure Tell(const Instruction, Text: String; Typ: TMsgBoxType);
begin
  Log(Instruction);
  SuppressibleTaskDialogMsgBox(Instruction, Text, Typ, MB_OK, [], 0, IDOK);
end;

// The labels of a task dialog's Yes and No buttons.
function YesNoLabels(const Yes, No: String): TArrayOfString;
begin
  SetArrayLength(Result, 2);
  Result[0] := Yes;
  Result[1] := No;
end;
