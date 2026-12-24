// The pages: full powers with nothing ticked, the agreement's page in the browser, the "N" edition's note and the
// Next button's caption, as no Ready page comes before the install.

// Next waits for an answer on the full powers page.
procedure FullClicked(Sender: TObject);
begin
  WizardForm.NextButton.Enabled := FullPage.SelectedValueIndex >= 0;
end;

// The full powers page after the tasks: Yes or No, a row high each and neither ticked, with one sentence on what a yes
// adds and a last line on where KeyXtend goes.
procedure CreateFullPage;
begin
  FullPage := CreateInputOptionPage(wpSelectTasks, CustomMessage('FullCaption'),
    CustomMessage('FullDesc'), CustomMessage('FullSub'), True, False);
  FullPage.CheckListBox.MinItemHeight := ScaleY(RowHeight);
  FullPage.Add(CustomMessage('FullYesItem'));
  FullPage.Add(CustomMessage('FullNoItem'));
  FullPage.CheckListBox.OnClickCheck := @FullClicked;
  WhereLabel := TNewStaticText.Create(FullPage);
  WhereLabel.Parent := FullPage.Surface;
  WhereLabel.AutoSize := False;
  WhereLabel.WordWrap := True;
  WhereLabel.Left := FullPage.CheckListBox.Left;
  WhereLabel.Width := FullPage.CheckListBox.Width;
end;

// Names the install folder as Windows resolves it and the room it needs, at the page's foot, below the answers.
procedure ShowWhere;
begin
  WhereLabel.Caption := FmtMessage(CustomMessage('Where'), [WizardDirValue, InstallMb]);
  WizardForm.AdjustLabelHeight(WhereLabel);
  WhereLabel.Top := FullPage.Surface.Height - WhereLabel.Height;
  FullPage.CheckListBox.Height := WhereLabel.Top - FullPage.CheckListBox.Top;
end;

// Opens the agreement's page in this language, as the person who started the installer.
procedure AgreementClicked(Sender: TObject);
var
  Code: Integer;
begin
  ShellExecAsOriginalUser('open', AgreementUrl + ActiveLanguage + AgreementExt, '', '',
    SW_SHOWNORMAL, ewNoWait, Code);
end;

// The agreement's browser button, as far from the window's edge as Cancel, on the other side; it fills the room up to
// Back, at most two buttons wide. Only its page shows it.
procedure CreateAgreementButton;
var
  Cancel: TNewButton;
  Left, Wide: Integer;
begin
  Cancel := WizardForm.CancelButton;
  Left := WizardForm.ClientWidth - Cancel.Left - Cancel.Width;
  Wide := WizardForm.BackButton.Left - (Cancel.Left - WizardForm.NextButton.Left - WizardForm.NextButton.Width) - Left;
  if Wide > Cancel.Width * 2 then
    Wide := Cancel.Width * 2;
  AgreementButton := TNewButton.Create(WizardForm);
  AgreementButton.Parent := WizardForm;
  AgreementButton.Caption := CustomMessage('OpenAgreement');
  AgreementButton.SetBounds(Left, Cancel.Top, Wide, Cancel.Height);
  AgreementButton.OnClick := @AgreementClicked;
  AgreementButton.Visible := False;
end;

// True when this Windows lacks one of the media libraries, as an "N" edition does.
function MediaMissing: Boolean;
var
  Dlls: TArrayOfString;
  I: Integer;
begin
  Result := False;
  Dlls := StringSplit(MediaDlls, [ListSep], stExcludeEmpty);
  for I := 0 to GetArrayLength(Dlls) - 1 do
    if not FileExists(ExpandConstant('{sys}\') + Dlls[I]) then
      Result := True;
end;

// Adds the "N" edition's note to the welcome page.
procedure NoteMedia;
begin
  if MediaMissing then
    WizardForm.WelcomeLabel2.Caption := WizardForm.WelcomeLabel2.Caption + #13#10#13#10 +
      CustomMessage('MediaPack');
end;

// The full powers page leads to the install, so its Next says Install; the agreement's button shows on its page.
procedure SetCaptions(CurPageID: Integer);
begin
  AgreementButton.Visible := CurPageID = wpLicense;
  if CurPageID = FullPage.ID then
  begin
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
    FullClicked(nil);
    ShowWhere;
  end
  else if CurPageID = wpFinished then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonFinish)
  else
    WizardForm.NextButton.Caption := SetupMessage(msgButtonNext);
end;

// Full powers: the answer on its page, or without questions the switch, else the last install's answer as read at the
// start.
function WantFull: Boolean;
begin
  if WizardSilent then
    Result := HasSwitch(FullPowersSwitch) or StoredFull
  else
    Result := FullPage.SelectedValueIndex = 0;
end;
