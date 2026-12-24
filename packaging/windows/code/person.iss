// The person removing KeyXtend, whom Inno cannot run anything as at uninstall: Windows' own record of this session's
// signed-in person names them, and the PC's admin-only list of profiles their folder. That record is undocumented, so
// any doubt (no record, a mismatch, a link on the way) keeps the data and asks nothing.

// This process's session, or none.
function SessionId: DWORD;
begin
  if not ProcessIdToSessionId(GetCurrentProcessId, Result) then
    Result := NoSession;
end;

// The account signed in to this session, by its SID, from the record only Windows writes; or empty.
function PersonSid: String;
begin
  if (SessionId = NoSession) or
    not RegQueryStringValue(HKLM64, SessionsKey + '\' + IntToStr(SessionId), SessionUser, Result) then
    Result := '';
end;

// The profile folder the PC's own list, which only an administrator can change, gives `Sid`, or empty.
function ProfileFolder(const Sid: String): String;
begin
  if (Sid = '') or not RegQueryStringValue(HKLM64, ProfilesKey + '\' + Sid, ProfileValue, Result) or
    (Pos(EnvMark, Result) > 0) or (Pos(UpMark, Result) > 0) then
    Result := '';
  Result := RemoveBackslashUnlessRoot(Result);
end;

// True when `Path` is a folder and no link of any kind (a reparse point).
function PlainFolder(const Path: String): Boolean;
var
  Found: TFindRec;
begin
  Result := FindFirst(Path, Found);
  if Result then
  begin
    Result := ((Found.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0) and
      ((Found.Attributes and FILE_ATTRIBUTE_REPARSE_POINT) = 0);
    FindClose(Found);
  end;
end;

// True when every folder from `Profile` down to its KeyXtend data folder exists and none is a link, so a delete there
// stays in the person's own folders.
function NoLinkOnTheWay(const Profile: String): Boolean;
var
  Steps: TArrayOfString;
  Path: String;
  I: Integer;
begin
  Path := Profile;
  Result := (Path <> '') and PlainFolder(Path);
  Steps := StringSplit(LocalData + '\' + DataDir, ['\'], stExcludeEmpty);
  for I := 0 to GetArrayLength(Steps) - 1 do
    if Result then
    begin
      Path := Path + '\' + Steps[I];
      Result := PlainFolder(Path);
    end;
end;

// The KeyXtend data folder of `Sid`: under their admin-listed profile, where their own record of it agrees, with no
// link on the way; else empty, which keeps the data.
function DataFolder(const Sid: String): String;
var
  Profile, Local, Own: String;
begin
  Result := '';
  Profile := ProfileFolder(Sid);
  Local := AddBackslash(Profile) + LocalData;
  if (Profile = '') or not RegQueryStringValue(HKEY_USERS, Sid + '\' + PersonKey, PersonData, Own) or
    not SameText(RemoveBackslashUnlessRoot(Own), Local) then
    Exit;
  if NoLinkOnTheWay(Profile) then
    Result := AddBackslash(Local) + DataDir;
end;

// Asks whether to keep the person's data; keep is the default, and the answer when nothing can be asked.
function KeepData(const Folder: String): Boolean;
begin
  Result := (Folder = '') or not DirExists(Folder);
  if not Result then
    Result := SuppressibleTaskDialogMsgBox(CustomMessage('DataTitle'),
      FmtMessage(CustomMessage('DataText'), [Folder]), mbConfirmation, MB_YESNO,
      YesNoLabels(CustomMessage('DataKeep'), CustomMessage('DataDelete')), 0, IDYES) = IDYES;
end;

// Removes the person's own start at sign-in, only when it names this install's program, with its Startup mark.
procedure RemovePersonRun(const Sid: String);
var
  Text: String;
begin
  if (Sid <> '') and RegQueryStringValue(HKEY_USERS, Sid + '\' + RunKey, RunValue, Text) and
    (Pos(Lowercase(AppFile(ProgramFile)), Lowercase(Text)) > 0) then
  begin
    RegDeleteValue(HKEY_USERS, Sid + '\' + RunKey, RunValue);
    RegDeleteValue(HKEY_USERS, Sid + '\' + MarksKey, RunValue);
  end;
end;
