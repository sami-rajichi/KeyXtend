// A running copy holds its session's mutex. The installed program's `--quit` asks it to end, through the shell, which
// a program with uiAccess needs; an install asks first and runs it as the person who started the installer. Opened as
// administrator it runs with those rights, shows nothing and ends, as at a removal.

// True while the mutex `Name` exists, also when its rights keep this account out, as another account's copy holds it
// then (an administrator approving for another person, or administrator protection).
function MutexHeld(const Name: String): Boolean;
var
  Handle: THandle;
begin
  Handle := OpenMutexW(SYNCHRONIZE, False, Name);
  Result := Handle <> 0;
  if Result then
    CloseHandle(Handle)
  else
    Result := DLLGetLastError = ERROR_ACCESS_DENIED;
end;

// True while any mutex of the list `Names` is held.
function AnyHeld(const Names: String): Boolean;
var
  Each: TArrayOfString;
  I: Integer;
begin
  Result := False;
  Each := StringSplit(Names, [ListSep], stExcludeEmpty);
  for I := 0 to GetArrayLength(Each) - 1 do
    if MutexHeld(Each[I]) then
      Result := True;
end;

// True while a copy runs in this session.
function CopyRunning: Boolean;
begin
  Result := MutexHeld(RunningMutex);
end;

// Ends the running copy through the installed program, as the person when `AsPerson`; true once no copy runs.
function QuitCopy(AsPerson: Boolean): Boolean;
var
  I, Code: Integer;
begin
  if FileExists(AppFile(ProgramFile)) then
    for I := 1 to QuitCalls do
      if AsPerson then
        ShellExecAsOriginalUser('', AppFile(ProgramFile), QuitFlag, '', SW_HIDE, ewWaitUntilTerminated, Code)
      else
        ShellExec('', AppFile(ProgramFile), QuitFlag, '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := not CopyRunning;
end;

// Before the files change: asks to close a running copy, and stops the install when the person says no.
function CloseBeforeInstall: String;
var
  Answer: Integer;
begin
  Result := '';
  if not CopyRunning then
    Exit;
  Answer := SuppressibleTaskDialogMsgBox(CustomMessage('RunningTitle'), CustomMessage('RunningText'),
    mbConfirmation, MB_YESNO, YesNoLabels(CustomMessage('CloseNow'), CustomMessage('CloseNot')), 0, IDYES);
  if Answer <> IDYES then
    Result := CustomMessage('MustClose')
  else
  begin
    WasRunning := True;
    // A copy that stays is closed by Windows' Restart Manager on the next check.
    QuitCopy(True);
  end;
end;

// Starts the program again after a silent update that closed it; nobody asked for it, so a start that cannot be says
// nothing.
procedure StartAgain;
begin
  if WizardSilent and WasRunning then
    OpenAsPerson(AppFile(ProgramFile));
end;

// The installed version is newer than this one, which would lose what the newer one wrote; `Installed` gets its name
// as Windows' list of programs shows it.
function NewerInstalled(var Installed: String): Boolean;
var
  Folder: String;
  MS, LS: Cardinal;
begin
  Result := RegQueryStringValue(HKLM64, UninstallKey, InstallFolder, Folder);
  if Result then
    Result := GetVersionNumbers(AddBackslash(Folder) + ProgramFile, MS, LS);
  if Result then
  begin
    Result := ComparePackedVersion(PackVersionNumbers(MS, LS),
      PackVersionComponents({#VersionParts})) > 0;
    if not RegQueryStringValue(HKLM64, UninstallKey, InstalledVersion, Installed) then
      GetVersionNumbersString(AddBackslash(Folder) + ProgramFile, Installed);
  end;
end;
