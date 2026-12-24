//! What box an element is, over a connection of one thread, and the word the ears give of a terminal in front.

use crate::a11y::{Facts, Mine, Node, Sight, Tree};
use kx_module_api::ports::{FieldChange, FieldKind};
use kx_platform::field::{Probe, kind};

/// Says whose an element is, ours being process `me`, and what box, over the connection `tree`.
pub(super) struct Boxes {
    pub tree: Tree,
    mine: Mine,
}

impl Boxes {
    /// What tells over `tree` for process `me`.
    pub(super) fn new(tree: Tree, me: u32) -> Self {
        Self {
            tree,
            mine: Mine::new(me),
        }
    }

    /// What kind of box `node` is.
    pub(super) fn kind(&self, node: Option<&Node>) -> FieldKind {
        node.map_or(FieldKind::Unknown, |n| self.named(n, self.tree.facts(n)))
    }

    /// The kind of `node` by its `facts`. One of a single line that shows marks for letters is a password box too,
    /// whatever role its app gave it.
    fn named(&self, node: &Node, facts: Facts) -> FieldKind {
        let t = self.tree.t;
        match kind(facts.boxed(t), || false) {
            FieldKind::Text if facts.one_line(t) && self.tree.hides(node) => FieldKind::Password,
            kind => kind,
        }
    }

    /// Box `node` by its `facts`; `None` when its app told half, unless that half marks a password box.
    fn told(&self, node: &Node, facts: Facts) -> Option<FieldChange> {
        let kind = self.named(node, facts);
        let box_id = node.id();
        (facts.told() || kind == FieldKind::Password).then_some(FieldChange { kind, box_id })
    }
}

impl Probe for Boxes {
    /// `None` is a window whose app tells nothing.
    type El = Option<Node>;

    fn ours(&self, el: &Option<Node>) -> bool {
        el.as_ref()
            .is_some_and(|node| self.mine.ours(&self.tree, node))
    }

    fn change(&self, el: &Option<Node>) -> Option<FieldChange> {
        let Some(node) = el else {
            return Some(FieldChange::UNSEEN);
        };
        self.told(node, self.tree.facts(node))
    }
}

/// The boxes as the ears hear them in front, which also says whether each is a terminal's.
pub(super) struct Front {
    pub boxes: Boxes,
    sight: Sight,
}

impl Front {
    /// The ears' side of `boxes`.
    pub(super) fn new(boxes: Boxes) -> Self {
        Self {
            boxes,
            sight: Sight::new(),
        }
    }
}

impl Probe for Front {
    type El = Option<Node>;

    fn ours(&self, el: &Option<Node>) -> bool {
        let ours = self.boxes.ours(el);
        if ours {
            self.sight.tell(false);
        }
        ours
    }

    fn change(&self, el: &Option<Node>) -> Option<FieldChange> {
        let (boxes, t) = (&self.boxes, self.boxes.tree.t);
        let facts = el.as_ref().map(|node| (node, boxes.tree.facts(node)));
        self.sight.tell(facts.is_some_and(|(_, f)| f.terminal(t)));
        facts.map_or(Some(FieldChange::UNSEEN), |(node, f)| boxes.told(node, f))
    }
}
