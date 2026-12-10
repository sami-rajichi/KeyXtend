// Long text in a theme font, drawn by distance field: lighter than Label's curves for Settings' many words and the
// clipboard panel's titles (P13, owner 2026-12-04), laid out as Label is and skipped by readers. Its edges are grey, as
// the app sets QSG_DISTANCEFIELD_ANTIALIASING=gray (harden.rs), since colour fringes showed in our see-through windows.
import QtQuick

Text {
    textFormat: Text.PlainText
    renderType: Text.QtRendering
    font.hintingPreference: Font.PreferNoHinting
    Accessible.ignored: true
}
