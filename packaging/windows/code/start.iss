// What must start with the person's own rights, never the installer's. Opened normally, Inno still holds the start from
// before Windows asked for the administrator; opened as administrator it holds none, so the running Explorer opens it.

const
  // What Inno gives its own elevated copy, which only the whole command line shows (seen in 7.1.1's log).
  SpawnSwitch = '{#SpawnSwitch}';
  // Explorer's list of its windows, as COM knows it, and the desktop's number there (ShellWindowTypeConstants).
  ShellWindowsId = '{9BA05972-F6A8-11CF-A442-00A0C90A8F39}';
  SWC_DESKTOP = 8;
  OpenVerb = 'open';

// True when Inno itself asked for the administrator, so it can still start things as the person who opened it.
function OpenedAsPerson: Boolean;
begin
  Result := Pos(SpawnSwitch, GetCmdTail) > 0;
end;

// Has the running Explorer open `Target`, so it gets Explorer's rights; false when none runs or it refuses.
function ThroughExplorer(const Target: String): Boolean;
var
  Shell: Variant;
  Desktop: Cardinal;
begin
  Desktop := SWC_DESKTOP;
  try
    Shell := IDispatch(CreateComObject(StringToGuid(ShellWindowsId)));
    Shell.Item(Desktop).Document.Application.ShellExecute(Target, '', '', OpenVerb, SW_SHOWNORMAL);
    Result := True;
  except
    Log('Explorer did not open it: ' + GetExceptionMessage);
    Result := False;
  end;
end;

// Opens `Target`, the program or a page, as the person at the screen; false when that cannot be, and then nothing opens.
function OpenAsPerson(const Target: String): Boolean;
var
  Code: Integer;
begin
  if OpenedAsPerson then
    Result := ShellExecAsOriginalUser(OpenVerb, Target, '', '', SW_SHOWNORMAL, ewNoWait, Code)
  else
    Result := ThroughExplorer(Target);
end;

// The last page's tick when the installer was opened as administrator: Inno's own start would pass those rights on, so
// the tick goes and Explorer starts the program.
procedure StartFromLastPage;
begin
  if WizardSilent or OpenedAsPerson or not WizardForm.RunList.Visible or (WizardForm.RunList.Items.Count = 0) then
    Exit;
  if not WizardForm.RunList.Checked[0] then
    Exit;
  WizardForm.RunList.Checked[0] := False;
  if not OpenAsPerson(AppFile(ProgramFile)) then
    Tell(CustomMessage('StartFailed'), '', mbError);
end;
