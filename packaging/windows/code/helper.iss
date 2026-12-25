// The setup helper (ADR-0115), hidden, from the install folder, once the files are in place and no copy runs. Full
// powers runs `--sign`; the simple way runs `--remove`, after the files put an unswitched program in place.

// Runs the helper with `Switch`, again while it answers "in use"; a helper that did not start counts as its own "not
// started".
function RunHelper(const Switch: String): Integer;
var
  Round, Code: Integer;
begin
  Result := CodeNotStarted;
  for Round := 1 to HelperTries do
  begin
    if Exec(AppFile(HelperFile), Switch, ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) then
      Result := Code
    else
      Result := CodeNotStarted;
    if Result <> CodeInUse then
      Exit;
    if Round < HelperTries then
      Sleep(HelperWaitMs);
  end;
end;

// What the person reads for the helper's `Code`: its message among the reasons, or one that names an unknown code.
function HelperReason(Code: Integer): String;
var
  Pairs, Pair: TArrayOfString;
  I: Integer;
begin
  Result := FmtMessage(CustomMessage('FailOther'), [IntToStr(Code)]);
  Pairs := StringSplit(Reasons, [ListSep], stExcludeEmpty);
  for I := 0 to GetArrayLength(Pairs) - 1 do
  begin
    Pair := StringSplit(Pairs[I], [PairSep], stAll);
    if (GetArrayLength(Pair) = 2) and (StrToIntDef(Pair[0], -1) = Code) then
      Result := CustomMessage(Pair[1]);
  end;
end;

// True when the program in place is the one this installer brought, not an older one a file in use kept.
function OursInPlace: Boolean;
begin
  try
    Result := CompareText(GetSHA256OfFile(AppFile(ProgramFile)), ProgramSha256) = 0;
  except
    Result := False;
  end;
end;

// Runs the helper with `Switch` on this installer's program and tells `Failed` and why when it fails. Another program
// in place keeps its powers untouched, and the person reads that the install is not complete.
procedure HelperStep(const Switch, Failed: String);
var
  Code: Integer;
begin
  if not OursInPlace then
  begin
    Tell(CustomMessage('Unfinished'), CustomMessage('FailChanged'), mbError);
    Exit;
  end;
  Code := RunHelper(Switch);
  if Code <> CodeDone then
    Tell(Failed, HelperReason(Code), mbError);
end;

// Full powers: signs the program; a failure leaves the simple way and says why.
procedure GiveFullPowers;
begin
  HelperStep(SignSwitch, CustomMessage('FullFailed'));
end;

// The simple way: takes away what an earlier full powers install added. Over any earlier install a failure names the
// certificate, as a failed try before may have left one; a first install has none to name.
procedure GoSimpleWay;
begin
  if WasHere then
    HelperStep(RemoveSwitch, CustomMessage('RemoveFailed'))
  else
    HelperStep(RemoveSwitch, CustomMessage('SimpleFailed'));
end;

// The whole PC's start at sign-in goes when its task is unticked, with the mark Windows' Startup page keeps.
procedure RemoveMachineRun;
begin
  RegDeleteValue(HKLM, RunKey, RunValue);
  RegDeleteValue(HKLM, MarksKey, RunValue);
end;
