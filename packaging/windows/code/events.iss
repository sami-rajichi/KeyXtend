// Inno's event functions, each handing over to the steps above.

var
  // At uninstall: the person removing KeyXtend, the data folder the question named, and whether it stays.
  Person: String;
  DataPath: String;
  KeepOwn: Boolean;

// Refuses an older version over a newer one, and reads once what the last install left: its answer and that it was.
function InitializeSetup: Boolean;
var
  Installed: String;
begin
  StoredFull := GetPreviousData(FullName, FullNo) = FullYes;
  WasHere := RegValueExists(HKLM64, UninstallKey, InstallFolder);
  Result := not NewerInstalled(Installed);
  if not Result then
    Tell(FmtMessage(CustomMessage('Older'), [Installed]), '', mbError);
end;

// Refuses another folder before the wizard shows, then makes the pages.
procedure InitializeWizard;
begin
  RefuseOtherFolder;
  GrowButtons;
  GrowRows;
  CreateFullPage;
  CreateAgreementButton;
  NoteMedia;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  SetCaptions(CurPageID);
end;

// A silent run skips the full powers page, as WantFull decides there from the switch and the last answer; shown, the
// page's Next waits for an answer, and Inno ends a silent run whose Next is off.
function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := WizardSilent and (PageID = FullPage.ID);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := (CurPageID <> FullPage.ID) or (FullPage.SelectedValueIndex >= 0);
  if CurPageID = wpFinished then
    StartFromLastPage;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := CloseBeforeInstall;
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
begin
  if WantFull then
    SetPreviousData(PreviousDataKey, FullName, FullYes)
  else
    SetPreviousData(PreviousDataKey, FullName, FullNo);
end;

// Once the files are in place: the start at sign-in, full powers or the simple way, and a silent update's restart.
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep <> ssPostInstall then
    Exit;
  if not WizardIsTaskSelected(SignInTask) then
    RemoveMachineRun;
  if WantFull then
    GiveFullPowers
  else
    GoSimpleWay;
  StartAgain;
end;

// Keeps an installer and the uninstaller apart, as the installer's own mutexes do; the data stays unless asked.
function InitializeUninstall: Boolean;
var
  Names: TArrayOfString;
  I: Integer;
begin
  KeepOwn := True;
  Result := not AnyHeld(SetupMutexes);
  if not Result then
  begin
    Tell(CustomMessage('SetupRunning'), '', mbError);
    Exit;
  end;
  Names := StringSplit(SetupMutexes, [ListSep], stExcludeEmpty);
  for I := 0 to GetArrayLength(Names) - 1 do
    CreateMutex(Names[I]);
end;

// Before the files go: the data question, the running copy, and the helper's removal of its certificate.
procedure BeforeRemoval;
var
  Code: Integer;
begin
  Person := PersonSid;
  DataPath := DataFolder(Person);
  KeepOwn := KeepData(DataPath);
  if CopyRunning then
    QuitCopy(False);
  Code := RunHelper(RemoveSwitch);
  if Code <> CodeDone then
    Tell(CustomMessage('RemoveFailed'), HelperReason(Code), mbError);
end;

// After the files went: the folder the question named when the person chose so and it still checks the same, their
// start at sign-in, and the PC's Startup mark.
procedure AfterRemoval;
begin
  if (not KeepOwn) and (DataPath <> '') and DirExists(DataPath) and SameText(DataFolder(Person), DataPath) then
    DelTree(DataPath, True, True, True);
  RemovePersonRun(Person);
  RegDeleteValue(HKLM, MarksKey, RunValue);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  case CurUninstallStep of
    usUninstall: BeforeRemoval;
    usPostUninstall: AfterRemoval;
  end;
end;
