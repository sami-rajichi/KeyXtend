// Sizes for one finger (ADR-0116): Back, Next and Cancel, each list's rows and each pair of choices at least the
// table's size at 100 %, scaled to the screen. The code lays them out left to right; Inno mirrors them for Arabic.

// Back, Next and Cancel at the table's size: the window grows by their extra height below the pages, and they widen
// from its right edge, keeping their gaps.
procedure GrowButtons;
var
  F: TWizardForm;
  Extra, Wide, High, Top, Edge, GapNext, GapBack, BevelTop, PagesHigh: Integer;
begin
  F := WizardForm;
  Extra := ScaleY(ButtonHeight) - F.NextButton.Height;
  if Extra < 0 then
    Extra := 0;
  Wide := ScaleX(ButtonWidth);
  if Wide < F.NextButton.Width then
    Wide := F.NextButton.Width;
  Top := F.NextButton.Top;
  High := F.NextButton.Height + Extra;
  Edge := F.ClientWidth - F.CancelButton.Left - F.CancelButton.Width;
  GapNext := F.CancelButton.Left - F.NextButton.Left - F.NextButton.Width;
  GapBack := F.NextButton.Left - F.BackButton.Left - F.BackButton.Width;
  BevelTop := F.Bevel.Top;
  PagesHigh := F.OuterNotebook.Height;
  F.ClientHeight := F.ClientHeight + Extra;
  F.Bevel.Top := BevelTop;
  F.OuterNotebook.Height := PagesHigh;
  F.CancelButton.SetBounds(F.ClientWidth - Edge - Wide, Top, Wide, High);
  F.NextButton.SetBounds(F.CancelButton.Left - GapNext - Wide, Top, Wide, High);
  F.BackButton.SetBounds(F.NextButton.Left - GapBack - Wide, Top, Wide, High);
end;

// Makes the choices `First` and `Second`, one above the other, a row high each, growing upwards; `Above` gives up the
// room.
procedure GrowPair(Above: TControl; First, Second: TNewRadioButton);
var
  Extra: Integer;
begin
  Extra := ScaleY(RowHeight) - Second.Height;
  if Extra <= 0 then
    Exit;
  Second.SetBounds(Second.Left, Second.Top - Extra, Second.Width, Second.Height + Extra);
  First.SetBounds(First.Left, First.Top - 2 * Extra, First.Width, First.Height + Extra);
  Above.Height := Above.Height - 2 * Extra;
end;

// Every list's rows and every pair of choices a row high: the tasks, the last page's start, the agreement's answers
// and the question to close programs.
procedure GrowRows;
var
  F: TWizardForm;
begin
  F := WizardForm;
  F.TasksList.MinItemHeight := ScaleY(RowHeight);
  F.RunList.MinItemHeight := ScaleY(RowHeight);
  GrowPair(F.LicenseMemo, F.LicenseAcceptedRadio, F.LicenseNotAcceptedRadio);
  GrowPair(F.PreparingMemo, F.PreparingYesRadio, F.PreparingNoRadio);
end;
