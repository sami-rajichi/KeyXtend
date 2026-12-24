//! Each part as `CycloneDX`'s JSON tells it; what nobody tells is left out, never guessed.

use serde_json::{Map, Value, json};

use super::super::script;
use super::About;
use crate::licences::{Crate, Inside, Shipped};

/// The field by which the rest of the list names a component.
pub(super) const REF: &str = "bom-ref";
/// The kinds of a component.
const PROGRAM: &str = "application";
const LIBRARY: &str = "library";
const DATA: &str = "data";
/// How a crate's old licence text parts its choices, and how SPDX does.
const OLD_OR: char = '/';
const OR: &str = " OR ";
/// How a web address starts.
const WEB: [&str; 2] = ["https://", "http://"];
/// The names of the list's own facts, after the program's.
const TARGET: &str = "target";
const COMMIT: &str = "commit";

/// The whole of `about`, which the list is of.
pub(super) fn whole(about: &About) -> Value {
    let facts = about.facts;
    let (product, version) = (&facts.product, &facts.version.text);
    json!({
        "type": PROGRAM,
        REF: format!("{product}@{version}"),
        "name": product,
        "version": version,
        "externalReferences": [
            { "type": "website", "url": facts.website },
            { "type": "vcs", "url": facts.repository },
        ],
    })
}

/// What the list says of itself: its subject `root`, the maker, and what the programs were built from and for.
pub(super) fn metadata(about: &About, root: &Value) -> Value {
    let facts = about.facts;
    let own = |name: &str, value: &str| {
        let name = format!("{}:{name}", facts.product.to_lowercase());
        json!({ "name": name, "value": value })
    };
    json!({
        "component": root,
        "supplier": { "name": facts.maker, "url": [script::maker_page(&facts.repository)] },
        "properties": [own(COMMIT, &about.commit.hash), own(TARGET, about.target)],
    })
}

/// The program of our own `package`.
pub(super) fn program(package: &str, version: &str) -> Value {
    json!({ "type": PROGRAM, REF: package, "name": package, "version": version })
}

/// The address of the crate `of` among all packages, as every list names it.
pub(super) fn purl(of: &Crate) -> String {
    format!("pkg:cargo/{}@{}", of.name, of.version.replace('+', "%2B"))
}

/// The crate `of`, whose package has the fingerprint `sum`.
pub(super) fn krate(of: &Crate, sum: &str) -> Value {
    let licence = of.licence.split(OLD_OR).map(str::trim);
    let licence = licence.collect::<Vec<_>>().join(OR);
    known([
        ("type", Some(LIBRARY.into())),
        (REF, Some(purl(of).into())),
        ("name", Some(of.name.clone().into())),
        ("version", Some(of.version.clone().into())),
        ("purl", Some(purl(of).into())),
        ("licenses", expression(&licence)),
        (
            "hashes",
            Some(json!([{ "alg": "SHA-256", "content": sum }])),
        ),
    ])
}

/// The part `of`, and the parts inside it.
pub(super) fn component(of: &Shipped) -> (Value, Vec<Value>) {
    let one = known([
        ("type", Some(if of.data { DATA } else { LIBRARY }.into())),
        (REF, Some(of.name.clone().into())),
        ("name", Some(of.name.clone().into())),
        ("version", of.version.clone().map(Value::from)),
        ("licenses", Some(words(&of.licence))),
        ("externalReferences", pages(&of.source)),
    ]);
    (one, of.inside.iter().map(inside).collect())
}

/// The part `of` inside Qt's files.
fn inside(of: &Inside) -> Value {
    known([
        ("type", Some(LIBRARY.into())),
        (REF, Some(of.id.clone().into())),
        ("name", Some(of.name.clone().into())),
        ("version", of.version.clone().map(Value::from)),
        ("purl", of.purl.clone().map(Value::from)),
        ("cpe", of.cpe.clone().map(Value::from)),
        ("copyright", of.copyright.clone().map(Value::from)),
        ("licenses", expression(&of.licence)),
        ("externalReferences", of.source.as_deref().and_then(pages)),
    ])
}

/// The fields that have a value.
fn known<const N: usize>(fields: [(&str, Option<Value>); N]) -> Value {
    let fields = fields.into_iter();
    let known = fields.filter_map(|(name, value)| Some((name.to_owned(), value?)));
    Value::Object(known.collect::<Map<_, _>>())
}

/// A licence that SPDX's own words tell; none when nothing does.
fn expression(licence: &str) -> Option<Value> {
    (!licence.is_empty()).then(|| json!([{ "expression": licence }]))
}

/// A licence in the table's words: by its SPDX name when it is one word, as every one-word licence there is.
fn words(licence: &str) -> Value {
    let field = if licence.contains(char::is_whitespace) {
        "name"
    } else {
        "id"
    };
    json!([{ "license": { field: licence } }])
}

/// The web addresses that `source` names; none when it names a place in the packages.
fn pages(source: &str) -> Option<Value> {
    let web = |w: &&str| WEB.iter().any(|start| w.starts_with(start));
    let pages = source.split_whitespace().filter(web);
    let pages = pages.map(|url| json!({ "type": "distribution", "url": url }));
    let pages: Vec<Value> = pages.collect();
    (!pages.is_empty()).then(|| pages.into())
}
