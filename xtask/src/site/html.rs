//! A strict reader of the site's HTML templates and drawings: tags with double-quoted attributes, words, comments, which it
//! drops, and a script element's content as data. Every element must be closed in order, so no page swallows the next one.

use super::names::{SCRIPT, SVG, VOID};

/// The marks around a comment, a closing tag's start, and a declaration's.
const COMMENT: [&str; 2] = ["<!--", "-->"];
const CLOSE: &str = "</";
const DECLARE: &str = "<!";
/// How an opening tag ends: one whose element holds nothing, or any other.
const WHOLE: &str = "/>";
const ENDS: [&str; 2] = [WHOLE, ">"];
/// The one declaration a page has, which its shell starts with.
pub(super) const DOCTYPE: &str = "<!DOCTYPE html>";

/// One attribute of a tag, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Attr {
    pub name: String,
    pub value: Option<String>,
    pub line: usize,
}

/// One piece of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Piece {
    Doctype,
    Open {
        name: String,
        attrs: Vec<Attr>,
        /// It ends with `/>`, as only a drawing's elements may.
        whole: bool,
    },
    Close(String),
    Words(String),
    /// A script element's content.
    Data(String),
}

/// A piece and the line it starts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Token {
    pub line: usize,
    pub piece: Piece,
}

/// Why a template did not read, and on which line.
pub(super) type Broken = (usize, String);

/// What is left to read, and its line.
struct Reader<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Reader<'a> {
    /// The next `n` bytes, which end at a character.
    fn take(&mut self, n: usize) -> &'a str {
        let (taken, rest) = self.rest.split_at(n);
        self.line += taken.matches('\n').count();
        self.rest = rest;
        taken
    }

    /// The text before the next `end`, which is passed too.
    fn until(&mut self, end: &str) -> Option<&'a str> {
        let at = self.rest.find(end)?;
        let found = self.take(at);
        self.take(end.len());
        Some(found)
    }

    /// The text up to the first character `stop` accepts, or to the end.
    fn run(&mut self, stop: impl Fn(char) -> bool) -> &'a str {
        let at = self.rest.find(stop).unwrap_or(self.rest.len());
        self.take(at)
    }
}

/// The pieces of the template `text`.
pub(super) fn read(text: &str) -> Result<Vec<Token>, Broken> {
    let mut from = Reader {
        rest: text,
        line: 1,
    };
    let mut tokens = Vec::new();
    while !from.rest.is_empty() {
        let line = from.line;
        let broken = |why: &str| (line, why.to_owned());
        if from.rest.starts_with(COMMENT[0]) {
            from.until(COMMENT[1])
                .ok_or_else(|| broken("a comment never ends"))?;
            continue;
        }
        let piece = if from.rest.starts_with(CLOSE) {
            from.take(CLOSE.len());
            let name = from.until(">").ok_or_else(|| broken("a tag never ends"))?;
            Piece::Close(name.trim().to_owned())
        } else if from.rest.starts_with(DECLARE) {
            let found = from.until(">").map(|d| format!("{d}>"));
            if !found.is_some_and(|d| d.eq_ignore_ascii_case(DOCTYPE)) {
                return Err(broken("only <!DOCTYPE html> may be declared"));
            }
            Piece::Doctype
        } else if from.rest.starts_with('<') {
            open(&mut from, line, &mut tokens)?;
            continue;
        } else {
            Piece::Words(from.run(|c| c == '<').to_owned())
        };
        tokens.push(Token { line, piece });
    }
    nest(&tokens)?;
    Ok(tokens)
}

/// Reads an opening tag into `tokens`, with the content of a script.
fn open(from: &mut Reader, line: usize, tokens: &mut Vec<Token>) -> Result<(), Broken> {
    from.take(1);
    // A drawing's names have capitals inside, as in `linearGradient`.
    let name = from.run(|c| !c.is_ascii_alphanumeric()).to_owned();
    if !name.starts_with(|c: char| c.is_ascii_lowercase()) {
        return Err((line, "a < starts no element in small letters".to_owned()));
    }
    let mut attrs = Vec::new();
    let end = loop {
        from.run(|c| !c.is_whitespace());
        if let Some(end) = ENDS.into_iter().find(|end| from.rest.starts_with(end)) {
            from.take(end.len());
            break end;
        }
        attrs.push(attr(from)?);
    };
    let whole = end == WHOLE;
    let data = name == SCRIPT && !whole;
    let piece = Piece::Open { name, attrs, whole };
    tokens.push(Token { line, piece });
    if data {
        let line = from.line;
        let end = format!("{CLOSE}{SCRIPT}>");
        let body = from
            .until(&end)
            .ok_or_else(|| (line, "a script never ends".to_owned()))?;
        let piece = Piece::Data(body.to_owned());
        tokens.push(Token { line, piece });
        let piece = Piece::Close(SCRIPT.to_owned());
        tokens.push(Token {
            line: from.line,
            piece,
        });
    }
    Ok(())
}

/// Reads one attribute: a name alone, or with a value in double quotes.
fn attr(from: &mut Reader) -> Result<Attr, Broken> {
    let line = from.line;
    let name = from
        .run(|c| !(c.is_ascii_alphanumeric() || c == '-'))
        .to_owned();
    if name.is_empty() {
        return Err((line, "a tag holds something that is no attribute".into()));
    }
    let value = if from.rest.starts_with("=\"") {
        from.take(2);
        let value = from.until("\"");
        let value = value.ok_or_else(|| (line, format!("the value of {name} never ends")))?;
        Some(value.to_owned())
    } else if from.rest.starts_with('=') {
        return Err((line, format!("the value of {name} needs double quotes")));
    } else {
        None
    };
    Ok(Attr { name, value, line })
}

/// `text`, which reads, without its comments.
pub(super) fn without_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(COMMENT[0]) {
        out.push_str(before);
        rest = after.split_once(COMMENT[1]).map_or("", |(_, next)| next);
    }
    out + rest
}

/// Refuses an element left open, closed twice or closed out of order.
fn nest(tokens: &[Token]) -> Result<(), Broken> {
    let mut open: Vec<(&str, usize)> = Vec::new();
    for token in tokens {
        match &token.piece {
            Piece::Open {
                name, whole: true, ..
            } => {
                if name != SVG && !open.iter().any(|(n, _)| *n == SVG) {
                    let why = "only an element of a drawing ends with />";
                    return Err((token.line, why.to_owned()));
                }
            }
            Piece::Open { name, .. } if !VOID.contains(&name.as_str()) => {
                open.push((name, token.line));
            }
            Piece::Close(name) => match open.pop() {
                Some((last, _)) if last == name => {}
                Some((last, line)) => {
                    let why = format!("</{name}> comes before <{last}> of line {line} is closed");
                    return Err((token.line, why));
                }
                None => return Err((token.line, format!("</{name}> closes nothing"))),
            },
            _ => {}
        }
    }
    match open.pop() {
        Some((name, line)) => Err((line, format!("<{name}> is never closed"))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
