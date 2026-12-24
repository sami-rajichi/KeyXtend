//! Anything that would load from elsewhere, and links off the table's list.

use super::{Kit, page};

const AT: &str = "pages/10-one.html, line 5";

#[test]
fn a_link_off_the_list_is_refused() {
    let bad = [
        "https://example.org/",
        "https://example.com/demonstration",
        "https://example.com/demo/../other",
        "http://example.com/demo",
        "//example.com/demo",
        "javascript:a()",
        "mailto:a",
        "other.html",
        "",
        "{{ $repository }}/%2e%2e/%2E%2e/other",
        "{{ $repository }}/.\t./other",
        "{{ $repository }}/a b",
    ];
    for address in bad {
        page(&format!("<a href=\"{address}\">{{{{ title }}}}</a>")).refused(AT, "the site's list");
    }
    let good = [
        "{{ $repository }}",
        "{{ $repository }}/issues",
        "{{ $website }}",
        "https://www.example.org/a?b=1#c",
    ];
    for address in good {
        let kit = page(&format!("<a href=\"{address}\">{{{{ title }}}}</a>"));
        assert!(kit.make().is_ok(), "{address}: {:?}", kit.make());
    }
}

#[test]
fn a_source_from_elsewhere_is_refused() {
    for src in [
        "https://example.com/demo/a.png",
        "a.png",
        "data:image/png;base64,AA==",
        "{{ $website }}",
    ] {
        page(&format!("<img src=\"{src}\" alt=\"{{{{ dot }}}}\">")).refused(AT, "needs a picture");
    }
}

/// A style with `rule` on its second line.
fn style(rule: &str) -> Kit {
    let kit = Kit::new();
    kit.put("site/styles/10-a.css", format!("a {{ }}\n{rule}\n"));
    kit
}

/// A script with `line` as its second.
fn script(line: &str) -> Kit {
    let kit = Kit::new();
    kit.put("site/scripts/10-a.js", format!("let b;\n{line}\n"));
    kit
}

#[test]
fn a_style_that_loads_from_elsewhere_is_refused() {
    let bad = [
        ("@import \"a.css\";", "may not load another"),
        ("@IMPORT 'a.css';", "may not load another"),
        (
            "p { background: url(https://example.com/demo/a.png) }",
            "is missing",
        ),
        (
            "p { background: URL( '//example.com/a.png' ) }",
            "is missing",
        ),
        (
            "p { background: url(data:image/png;base64,AA==) }",
            "is missing",
        ),
        ("p { background: url(never", "never ends"),
        ("p { background: image-set(\"a.png\" 1x) }", "only url"),
        (
            "p { background: IMAGE-SET(\"//host/a.png\" 1x) }",
            "only url",
        ),
        (
            "p { background: -webkit-image-set(url(dot.svg) 1x, 'b.png' 2x) }",
            "only url",
        ),
        ("p { background: u\\72l(a.png) }", "a \\ may stand"),
        ("@\\69mport \"a.css\";", "a \\ may stand"),
        (
            "p { background: url(shot.svg) }",
            "only pictures for all languages",
        ),
    ];
    for (rule, why) in bad {
        style(rule).refused("styles/10-a.css, line 2", why);
    }
}

#[test]
fn a_style_takes_a_set_of_its_own_pictures_and_any_quoted_words() {
    let good = [
        "p { background: image-set(url(\"dot.svg\") 1x, url(dot.svg) 2x) }",
        "p::before { content: \"\\201C // ( \" }",
    ];
    for rule in good {
        let made = style(rule).make();
        assert!(made.is_ok(), "{rule}: {made:?}");
    }
}

#[test]
fn a_script_that_loads_from_elsewhere_is_refused() {
    let elsewhere = "would load from elsewhere";
    let bad = [
        ("fetch(\"a\");", "fetch may not stand"),
        ("window.fetch (a);", "fetch may not stand"),
        ("import a from \"b\";", "import may not stand"),
        ("document.cookie = 1;", "cookie may not stand"),
        (
            "a.src = \"https://elsewhere.example.org/a.js\";",
            "a web address",
        ),
        ("a.src = '//elsewhere.example.org/a.js';", elsewhere),
        ("a = `//elsewhere.example.org`;", elsewhere),
        ("a.src = \"\\/\\/host/a.js\";", elsewhere),
        ("a.src = \"/\\/host/a.js\";", elsewhere),
        ("a.src = \"https:/host\";", elsewhere),
        ("a.src = \"HTTP:host\";", elsewhere),
        ("a.src = \"https:\\/\\/host\";", elsewhere),
    ];
    for (line, why) in bad {
        script(line).refused("scripts/10-a.js, line 2", why);
    }
    let good = "let prefetched = important; // fetched\n\
                const ns = \"http://www.w3.org/2000/svg\";\nlet note = /^\\/\\/ a\\/b/;";
    assert!(script(good).make().is_ok(), "{:?}", script(good).make());
}

#[test]
fn a_quote_its_line_leaves_open_hides_nothing() {
    for rule in [
        "p { content: \"a }\nq { background: image-set(\"//host/a.png\" 1x) } /* \" */",
        "p { content: 'a }\nq { background: url('dot.svg') } /* ' */",
    ] {
        style(rule).refused("styles/10-a.css, line 2", "never ends");
    }
    let made = style("p::before { content: \"a\\\nb\" }").make();
    assert!(made.is_ok(), "a \\ takes it to the next line: {made:?}");
}

#[test]
fn a_scheme_may_stand_alone_in_quotes_and_is_joined_to_nothing() {
    for line in [
        "if (location.protocol === \"https:\") b = 1;",
        "b = ['http:', `https:`].includes(location.protocol);",
    ] {
        assert!(script(line).make().is_ok(), "{:?}", script(line).make());
    }
    for line in [
        "a.src = \"https:\" + \"/host\";",
        "a.src = b + 'https:';",
        "a.src = \"https:';",
        "a.src = \"https: \";",
        "a.src = https:;",
        "a.src = \"https:/host\", b = \"https:\";",
    ] {
        script(line).refused("scripts/10-a.js, line 2", "would load from elsewhere");
    }
}
