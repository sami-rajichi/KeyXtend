// The ids the gates find Settings' parts by in any language (kx-gates-p13.toml [g7]): each row carries its owner and
// key, a feature its id, each footer action its act, the pager's and heading's buttons their parts, and the typed line's
// field its sub-page.
import QtQuick
import QtTest
import "../qml"
import "fixtures/settingslists.js" as Lists
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_ids"
        host: root

        // The languages each check runs in: one left to right, one right to left.
        readonly property var tags: ["en", "ar"]

        // `group`, a dot and `part`, as `res.uid` joins them.
        function uid(group, part) {
            return group + "." + part;
        }

        function test_each_row_carries_its_owner_and_key() {
            for (const tag of tags) {
                const [win] = opened(tag);
                const v = Kit.showing(tag, "domains");
                show(win, v);
                for (const r of v.rows)
                    compare(rowOf(win, r).Accessible.id, uid(uid(names.ids.row, r.owner), r.key), tag + " " + r.key);
                win.visible = false;
            }
        }

        function test_each_feature_carries_its_id_and_advanced_its_part() {
            for (const tag of tags) {
                const [win] = opened(tag);
                const v = Kit.copy(Lists.views[tag].features);
                show(win, v);
                for (const f of v.features)
                    compare(control(win, f.name, Accessible.Grouping).Accessible.id, uid(uid(names.ids.row, names.subs.features), f.id), tag + " " + f.id);
                const top = Kit.showing(tag, "domains");
                top.hasAdvanced = true;
                show(win, top);
                compare(control(win, top.names.advanced).Accessible.id, uid(names.ids.head, names.acts.advanced), tag);
                win.visible = false;
            }
        }

        function test_each_footer_action_carries_its_act_and_the_typed_field_its_sub_page() {
            for (const tag of tags) {
                const [win] = opened(tag);
                const v = Kit.copy(Lists.views[tag].typed);
                show(win, v);
                for (const a of v.acts)
                    compare(control(win, a.name, Accessible.Button).Accessible.id, uid(names.ids.foot, a.act), tag + " " + a.act);
                const fields = Kit.all(win.page, o => o.visible && o.Accessible.role === Accessible.EditableText);
                compare(fields.length, 1, tag + ": one field");
                compare(fields[0].Accessible.id, uid(names.ids.field, names.subs.endings), tag);
                win.visible = false;
            }
        }

        function test_the_pagers_buttons_carry_their_parts_in_the_footer() {
            for (const tag of tags) {
                const [win] = opened(tag);
                const [one] = Kit.paged(tag);
                show(win, one);
                for (const part of ["previous", "next"])
                    compare(control(win, one.names[part]).Accessible.id, uid(names.ids.foot, names.ids[part]), tag + " " + part);
                win.visible = false;
            }
        }
    }
}
