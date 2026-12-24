//! What a text holds, from Fluent's own syntax tree: words, facts, other texts, quoted words and choices by a fact.

use fluent_syntax::ast::{Expression, InlineExpression, Pattern, PatternElement, VariantKey};
use fluent_syntax::unicode::unescape_unicode_to_string;

use super::marks::{self, Kind, Mark};
use super::{DOT, TERM};

/// What Fluent writes for an escape that names no character.
const NO_CHARACTER: char = '\u{fffd}';

/// A part of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    /// Words as typed.
    Words(String),
    /// Words in quotes inside a place, whose escapes are read.
    Quoted(String),
    Fact(String),
    /// Another text, by its id.
    Text(String),
    /// The first line whose key fits the fact `by`, else the line at `other`.
    Choice {
        by: String,
        arms: Vec<Arm>,
        other: usize,
    },
    /// One of the site's marks starts or ends.
    Open(Mark),
    Close(Kind),
}

/// One line of a choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Arm {
    pub key: Key,
    pub parts: Vec<Part>,
}

/// What a line of a choice is named: a word or a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Key {
    Word(String),
    Number(String),
}

/// How a text is read: whether it may hold the site's marks, and whether it is a term.
#[derive(Debug, Clone, Copy)]
pub(super) struct Reading {
    pub marks: bool,
    pub term: bool,
}

/// The parts of `pattern`, or why this tool does not fill it in.
pub(super) fn read(pattern: &Pattern<&str>, how: Reading) -> Result<Vec<Part>, String> {
    let mut parts = Vec::new();
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } if how.marks => {
                parts.extend(marks::split(value)?);
            }
            PatternElement::TextElement { value } => parts.push(Part::Words((*value).to_owned())),
            PatternElement::Placeable { expression } => parts.push(place(expression, how)?),
        }
    }
    Ok(parts)
}

/// The part a place holding `expression` stands for.
fn place(expression: &Expression<&str>, how: Reading) -> Result<Part, String> {
    let part = match expression {
        Expression::Inline(inline) => self::inline(inline, how)?,
        Expression::Select { selector, variants } => {
            let InlineExpression::VariableReference { id } = selector else {
                return Err("a choice here goes by a fact alone".to_owned());
            };
            let mut arms = Vec::new();
            for variant in variants {
                let key = match variant.key {
                    VariantKey::Identifier { name } => Key::Word(name.to_owned()),
                    VariantKey::NumberLiteral { value } => Key::Number(value.to_owned()),
                };
                let parts = read(&variant.value, how)?;
                arms.push(Arm { key, parts });
            }
            let other = variants.iter().position(|v| v.default).unwrap_or_default();
            let by = id.name.to_owned();
            Part::Choice { by, arms, other }
        }
    };
    // Fluent gives a term no fact of the text that names it.
    let fits = match &part {
        Part::Quoted(_) => true,
        Part::Text(id) => id.starts_with(TERM),
        _ => false,
    };
    if how.term && !fits {
        return Err("a name that starts with a dash takes no fact and no text".to_owned());
    }
    Ok(part)
}

/// The part `inline` stands for.
fn inline(inline: &InlineExpression<&str>, how: Reading) -> Result<Part, String> {
    match inline {
        InlineExpression::StringLiteral { value } => {
            let read = unescape_unicode_to_string(value);
            if read.contains(NO_CHARACTER) && !value.contains(NO_CHARACTER) {
                return Err(format!("“{value}” names a character that is none"));
            }
            Ok(Part::Quoted(read.into_owned()))
        }
        InlineExpression::VariableReference { id } => Ok(Part::Fact(id.name.to_owned())),
        InlineExpression::MessageReference { id, attribute } => {
            let under = attribute.as_ref().map(|a| format!("{DOT}{}", a.name));
            Ok(Part::Text([id.name, &under.unwrap_or_default()].concat()))
        }
        InlineExpression::TermReference {
            id,
            attribute: None,
            arguments: None,
        } => Ok(Part::Text(format!("{TERM}{}", id.name))),
        InlineExpression::TermReference { id, .. } => Err(format!(
            "{TERM}{} gets a value or a name under it here, which this tool does not fill in",
            id.name
        )),
        InlineExpression::NumberLiteral { value } => Err(format!(
            "{{ {value} }} is a number, which Fluent may write otherwise; type it as words"
        )),
        InlineExpression::FunctionReference { id, .. } => Err(format!(
            "{} is a function, which this tool does not fill in",
            id.name
        )),
        InlineExpression::Placeable { expression } => place(expression, how),
    }
}

/// Shows `see` every part in `parts`, those of each choice's lines too.
pub(crate) fn visit<'a>(parts: &'a [Part], see: &mut impl FnMut(&'a Part)) {
    for part in parts {
        see(part);
        if let Part::Choice { arms, .. } = part {
            for arm in arms {
                visit(&arm.parts, see);
            }
        }
    }
}
