// Sets a window's taskbar icon from a picture drawn at run time, through Qt's own QWindow::setIcon with no OS call:
// the Settings window takes the gear tile it draws, so no icon file ships. src/bridges/settings.rs calls it.
#pragma once

#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtGui/QImage>
#include <QtGui/QPixmap>
#include <QtGui/QWindow>

namespace kxui {

// Gives each of our windows titled `title` `picture` as its icon; false for an empty picture or no such window. It
// reads Qt's window list, so call it on the GUI thread.
inline bool window_icon(const QString &title, const QImage &picture)
{
    if (picture.isNull() || title.isEmpty())
        return false;
    const QIcon icon(QPixmap::fromImage(picture));
    bool set = false;
    for (QWindow *window : QGuiApplication::allWindows()) {
        if (window->title() != title)
            continue;
        window->setIcon(icon);
        set = true;
    }
    return set;
}

} // namespace kxui
