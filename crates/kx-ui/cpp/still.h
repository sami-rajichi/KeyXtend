// A pointer that lies still on a window that asks for it counts as gone after a while, for systems that never tell that
// it left (ADR-0074); src/bridges/still.rs calls these on the Qt GUI thread.
#pragma once

#include <QtCore/QCoreApplication>
#include <QtCore/QEvent>
#include <QtCore/QObject>
#include <QtCore/QPointer>
#include <QtCore/QTimer>
#include <QtGui/QMouseEvent>
#include <QtQuick/QQuickWindow>

#include "kx-ui-build.h"
#include "watch.h"

#include <algorithm>
#include <cstdint>
#include <memory>

#if defined(KX_UI_PROBES)
#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>
#endif

namespace kxui {

// The property a window's QML sets to true when its hovers only show a name or a light, so they may end early. Any other
// window keeps its hover, as one may do something with it: the voice bar stays while the pointer is on it.
inline constexpr char hover_ends[] = "hoverEnds";

// Tells such a window that the pointer left it once `ms` pass with no sign of the pointer and no button held. A pointer
// that lies there still is back with its next move or click.
class Still : public QObject
{
public:
    explicit Still(std::uint64_t ms)
    {
        timer.setSingleShot(true);
        timer.setInterval(int(std::min<std::uint64_t>(ms, std::uint64_t(INT32_MAX))));
        connect(&timer, &QTimer::timeout, this, &Still::leave);
        QCoreApplication::instance()->installEventFilter(this);
    }

    ~Still() override
    {
        if (auto *app = QCoreApplication::instance())
            app->removeEventFilter(this);
    }

protected:
    bool eventFilter(QObject *watched, QEvent *event) override
    {
        switch (event->type()) {
        case QEvent::MouseMove:
        case QEvent::MouseButtonPress:
        case QEvent::MouseButtonDblClick:
        case QEvent::MouseButtonRelease:
            if (auto *quick = qobject_cast<QQuickWindow *>(watched); quick && quick->property(hover_ends).toBool())
                heard(quick, *static_cast<QMouseEvent *>(event));
            break;
        case QEvent::Leave:
            if (watched == window)
                timer.stop();
            break;
        default:
            break;
        }
        return QObject::eventFilter(watched, event);
    }

private:
    // A sign of the pointer on `quick`. A click where it lay all along brings no move, so a move goes ahead of it to bring
    // its hover back.
    void heard(QQuickWindow *quick, const QMouseEvent &told)
    {
        if (gone && told.type() != QEvent::MouseMove) {
            QMouseEvent back(QEvent::MouseMove, told.position(), told.globalPosition(), Qt::NoButton, Qt::NoButton,
                             told.modifiers());
            QCoreApplication::sendEvent(quick, &back);
        }
        gone = false;
        window = quick;
        held = told.buttons() != Qt::NoButton;
        timer.start();
    }

    // A held button's release comes in any case, and starts the wait again.
    void leave()
    {
        if (!window || held)
            return;
        gone = true;
        QEvent left(QEvent::Leave);
        QCoreApplication::sendEvent(window, &left);
    }

    QTimer timer;
    QPointer<QQuickWindow> window;
    bool held = false;
    bool gone = false;
};

// Counts a pointer still for `ms` as gone; null before Qt's app object exists or off its thread.
inline std::unique_ptr<Still> still_new(std::uint64_t ms)
{
    return on_app_thread() ? std::make_unique<Still>(ms) : nullptr;
}

#if defined(KX_UI_PROBES)
// Tells the window titled `title` of the pointer at `x`, `y` as the system would: a move, or with `click` the left button
// going down when `held`, else up; false when there is no such window. Debug builds only.
inline bool point_at(const QString &title, int x, int y, bool click, bool held)
{
    for (QWindow *window : QGuiApplication::allWindows()) {
        if (window->title() != title)
            continue;
        const QPointF at(x, y);
        const auto turn = held ? QEvent::MouseButtonPress : QEvent::MouseButtonRelease;
        QMouseEvent told(click ? turn : QEvent::MouseMove, at, window->mapToGlobal(at),
                         click ? Qt::LeftButton : Qt::NoButton, held ? Qt::LeftButton : Qt::NoButton,
                         Qt::NoModifier);
        QCoreApplication::sendEvent(window, &told);
        return true;
    }
    return false;
}
#endif

} // namespace kxui
