//! The session over the items of one profile.

use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use ip_model::{DisplayItem, DisplayItems, FileFormat, Profile};

use crate::autosave::Autosave;
use crate::canvas::UnderWay;
use crate::history::History;
use crate::node::{IdSource, ItemId, Node};
use crate::tree::Tree;

/// The items of one profile being edited. The program keeps one for each profile, so
/// that each has its own selection and history.
#[derive(Debug)]
pub struct EditSession {
    pub(crate) profile: Profile,
    pub(crate) format: FileFormat,
    pub(crate) tree: Tree,
    pub(crate) ids: IdSource,
    pub(crate) selection: HashSet<ItemId>,
    /// Where a selection with Shift starts from.
    pub(crate) anchor: Option<ItemId>,
    pub(crate) history: History,
    /// Grows with every change of the items.
    pub(crate) revision: u64,
    pub(crate) dirty: bool,
    pub(crate) published: OnceLock<Arc<[DisplayItem]>>,
    pub(crate) autosave: Autosave,
    /// The drag or resize on a canvas that has not ended.
    pub(crate) under_way: Option<UnderWay>,
}

impl EditSession {
    /// A session over a list read from a file, or an empty one. The effects the C#
    /// program has while reading are applied, to the profile too.
    pub fn new(mut profile: Profile, mut list: DisplayItems) -> Self {
        profile.normalize();
        list.normalize();
        let mut session = Self {
            profile,
            format: list.format,
            tree: Tree::default(),
            ids: IdSource::default(),
            selection: HashSet::new(),
            anchor: None,
            history: History::default(),
            revision: 0,
            dirty: false,
            published: OnceLock::new(),
            autosave: Autosave::default(),
            under_way: None,
        };
        session.tree = session.grown(list.items);
        session
    }

    pub(crate) fn grown(&mut self, items: Vec<DisplayItem>) -> Tree {
        let node = |item| Node::new(item, &mut self.ids);
        Tree(items.into_iter().map(node).collect())
    }

    /// The profile, whose font, color and size new items take.
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Takes the profile as changed elsewhere.
    pub fn set_profile(&mut self, mut profile: Profile) {
        profile.normalize();
        self.profile = profile;
    }

    /// The rows of the list, the first drawn at the bottom.
    pub fn nodes(&self) -> &[Node] {
        &self.tree.0
    }

    /// The row of an item, at any depth; `None` once it is gone.
    pub fn node(&self, id: ItemId) -> Option<&Node> {
        self.tree.find(id)
    }

    /// The items as they are now, for whoever draws them: an unchanging copy, replaced
    /// by a new one after a change.
    pub fn items(&self) -> Arc<[DisplayItem]> {
        let build = || self.tree.0.iter().map(Node::to_item).collect();
        Arc::clone(self.published.get_or_init(build))
    }

    /// The list as it is written to the file.
    pub(crate) fn document(&self) -> DisplayItems {
        DisplayItems {
            items: self.items().to_vec(),
            format: self.format.clone(),
        }
    }

    /// There are changes not saved by the user.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}
