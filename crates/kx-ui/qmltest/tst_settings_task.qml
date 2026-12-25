// The Settings window's icon and its own taskbar button (P14): asked for before it first shows, as desktops read both
// then, again on a new title or scale, kept while minimised, and let go once it hid or as it goes.
import QtQuick
import QtTest
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_task"
        host: root

        // What `settings` was asked of the button, in order.
        function asked(settings) {
            return settings.calls.filter(c => c.indexOf("dress") >= 0);
        }

        function test_its_button_comes_before_it_shows_and_goes_once_it_hid() {
            const [win, settings] = opened("en");
            const dress = "dress " + win.devicePixelRatio;
            compare(asked(settings), [dress]);
            win.minimise();
            win.ask();
            compare(asked(settings), [dress], "minimised, it keeps them");
            settings.lang = "ar";
            settings.viewChanged();
            compare(asked(settings), [dress, dress + " shown"], "a new title");
            win.shut();
            compare(asked(settings), [dress, dress + " shown", "undress"]);
            settings.lang = "fr";
            settings.viewChanged();
            compare(asked(settings).length, 3, "nothing while it hides");
            win.ask();
            compare(asked(settings)[3], dress);
        }

        // The icon's sizes follow the screen's scale, also one the window meets only as it is made there.
        function test_a_new_scale_draws_its_icon_again() {
            const [win, settings] = opened("en");
            const scale = Kit.all(win.contentItem, o => o.keep !== undefined)[0];
            const [one, two] = [scale.ratio, scale.ratio * 2];
            win.shut();
            settings.calls = [];
            settings.making = () => scale.ratio = two;
            win.ask();
            scale.ratio = one;
            compare(asked(settings), ["dress " + one, "dress " + two, "dress " + one + " shown"]);
        }

        // It goes while open, as at Quit: its button goes first.
        function test_a_window_that_goes_while_open_lets_its_button_go() {
            const [win, settings] = opened("en");
            settings.win = null;
            win.destroy();
            tryVerify(() => asked(settings).indexOf("undress") > 0, 2000, "it goes");
        }
    }
}
