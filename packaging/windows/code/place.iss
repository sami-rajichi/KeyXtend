// The install folder is fixed (ADR-0116), as only an administrator can change what lies in Program Files. The command
// line can still name another one, which is refused before anything is written.

procedure ExitProcess(Code: UINT);
  external 'ExitProcess@kernel32.dll stdcall';

// The one folder this install goes to: where KeyXtend already is, as an update keeps its place, else Inno's default.
function HomeFolder: String;
begin
  if not RegQueryStringValue(HKLM64, UninstallKey, InstallFolder, Result) or (Result = '') then
    Result := ExpandConstant('{#Home}');
  Result := RemoveBackslashUnlessRoot(Result);
end;

// Ends the installer with a message and its own exit code when another folder was named. Inno gives its own codes only,
// so the process ends itself, after its temporary folder went.
procedure RefuseOtherFolder;
begin
  if SameText(RemoveBackslashUnlessRoot(WizardDirValue), HomeFolder) then
    Exit;
  Tell(FmtMessage(CustomMessage('OtherFolder'), [HomeFolder]), '', mbError);
  DelTree(ExpandConstant('{tmp}'), True, True, True);
  ExitProcess({#OtherFolderExit});
end;
