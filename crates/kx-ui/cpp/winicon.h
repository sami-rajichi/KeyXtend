// Gives a window an icon with a picture for each size a system shows it at, through Qt's own QWindow::setIcon with no
// OS call: the Settings window takes its own drawing, not the app's. src/bridges/settings.rs calls it.
#pragma once

#include <QtCore/QSize>
#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtGui/QImage>
#include <QtGui/QImageReader>
#include <QtGui/QPixmap>
#include <QtGui/QWindow>

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iterator>

#include "rust/cxx.h"

namespace kxui {

// Gives each of our windows titled `title` an icon drawn at each of `sides`, in pixels, from file `small` below
// `small_below` and file `full` from there up. It makes a window Qt has not made yet, so the system can be told of it
// before it shows. Returns the last picture as straight RGBA, or nothing when a file does not read or no window has
// the title; call it on the GUI thread.
inline rust::Vec<std::uint8_t> window_icon(rust::Str title, rust::Str full, rust::Str small, std::int32_t small_below,
                                           rust::Slice<const std::int32_t> sides)
{
    const auto text = [](rust::Str s) { return QString::fromUtf8(s.data(), qsizetype(s.size())); };
    QIcon icon;
    QImage art;
    for (const std::int32_t side : sides) {
        QImageReader reader(text(side < small_below ? small : full));
        reader.setScaledSize(QSize(side, side));
        art = reader.read();
        if (art.isNull())
            return {};
        icon.addPixmap(QPixmap::fromImage(art));
    }
    bool set = false;
    const QString name = text(title);
    for (QWindow *window : QGuiApplication::allWindows()) {
        if (name.isEmpty() || window->title() != name)
            continue;
        window->create();
        window->setIcon(icon);
        set = true;
    }
    rust::Vec<std::uint8_t> rgba;
    if (!set || art.isNull())
        return rgba;
    art.convertTo(QImage::Format_RGBA8888);
    rgba.reserve(std::size_t(art.sizeInBytes()));
    std::copy(art.constBits(), art.constBits() + art.sizeInBytes(), std::back_inserter(rgba));
    return rgba;
}

} // namespace kxui
