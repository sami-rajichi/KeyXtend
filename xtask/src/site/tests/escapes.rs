//! No value ends the place it stands in: a text, an attribute or the script's data.

use super::Kit;
use super::made::between;

/// Everything that could end a place.
const ALL: &str = "<i> \"&\" </script> </p>";

#[test]
fn a_value_stays_whole_in_each_place() {
    let kit = Kit::new();
    kit.text(
        &format!("all = {{\"{}\"}}\n", ALL.replace('"', "\\\"")),
        "<p title=\"{{ all }}\">{{ all }}</p><script type=\"application/json\" id=\"{{ $lang }}-d\">[{{ all }}]</script>",
    );
    let made = kit.make().unwrap();
    let escaped = "&lt;i&gt; \"&amp;\" &lt;/script&gt; &lt;/p&gt;";
    assert!(made.contains(&format!(">{escaped}</p>")), "{made}");
    let attribute = escaped.replace('"', "&quot;");
    assert!(
        made.contains(&format!("<p title=\"{attribute}\">")),
        "{made}"
    );
    let data = between(&made, "id=\"en-d\">", "</script>");
    assert_eq!(serde_json::from_str::<[String; 1]>(data).unwrap(), [ALL]);
}

#[test]
fn markup_typed_in_a_text_is_refused() {
    for typed in ["<i>a</i>", "a<br>", "a&nbsp;b", "a &#64; b", "<!-- a -->"] {
        let kit = Kit::new();
        kit.text(&format!("all = {typed}\n"), "<p>{{ all }}</p>");
        kit.refused("text/", "line 4: ");
    }
    for fine in ["a < b", "R&D", "a & b;", "a -> b"] {
        let kit = Kit::new();
        kit.text(&format!("all = {fine}\n"), "<p>{{ all }}</p>");
        assert!(kit.make().is_ok(), "{fine}: {:?}", kit.make());
    }
}

#[test]
fn a_script_or_style_that_would_end_itself_is_refused() {
    for body in ["let a = \"</script>\";\n", "let a = \"<!--\";\n"] {
        let kit = Kit::new();
        kit.put("site/scripts/10-a.js", body);
        kit.refused("scripts/10-a.js, line 1", "would end");
    }
    let kit = Kit::new();
    kit.put(
        "site/styles/10-a.css",
        "p { }\na { content: \"</style>\" }\n",
    );
    kit.refused("styles/10-a.css, line 2", "would end");
}
