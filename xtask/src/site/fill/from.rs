//! What the page is filled from: the templates, the texts and facts, and the builder's own parts.

use super::super::address::Links;
use super::super::facts::Facts;
use super::super::html::Token;
use super::super::shots::Shots;
use super::super::texts::Texts;
use super::super::ways::Ways;
use crate::licences::Notice;

/// A template, read.
#[derive(Debug, Default)]
pub(in crate::site) struct Template {
    pub name: String,
    pub tokens: Vec<Token>,
    /// It is the shell around the pages.
    pub shell: bool,
}

/// What the builder puts in the shell itself: the head's start, and the page's style and script elements.
#[derive(Debug, Default)]
pub(in crate::site) struct Own {
    pub head: String,
    pub style: String,
    pub script: String,
}

/// What the page is filled from.
pub(in crate::site) struct Inputs<'a> {
    pub texts: &'a [Texts],
    pub facts: &'a Facts,
    pub links: &'a Links,
    pub own: &'a Own,
    pub shots: &'a Shots,
    pub ways: &'a Ways,
    pub notices: &'a [Notice],
}
