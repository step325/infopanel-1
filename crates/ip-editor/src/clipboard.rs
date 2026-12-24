//! Copy and paste, which the Windows program does not have. What is copied is the XML
//! of the items, with the profile it comes from, whose images go along.

use std::path::Path;

use ip_model::{
    DisplayItem, DisplayItems, GaugeImage, Guid, ImageProperties, read_display_items,
    write_display_items,
};
use ip_store::Store;

use crate::EditorError;
use crate::add::target_group;
use crate::duplicate::{COPY_OFFSET, offset};
use crate::node::Node;
use crate::session::EditSession;

/// What was copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clipping {
    source: Guid,
    xml: Vec<u8>,
}

/// Every image an item shows from a file, its own or those of a gauge or group.
fn images(item: &mut DisplayItem) -> Vec<&mut ImageProperties> {
    match item {
        DisplayItem::Image(it) => vec![&mut it.image],
        DisplayItem::SensorImage(it) => vec![&mut it.image],
        DisplayItem::Gauge(it) => {
            let images = it.images.iter_mut().filter_map(|image| match image {
                GaugeImage::Image(image) => Some(&mut image.image),
                GaugeImage::Opaque(_) => None,
            });
            images.collect()
        }
        DisplayItem::Group(it) => it.items.iter_mut().flat_map(images).collect(),
        _ => Vec::new(),
    }
}

/// Copies the files the items name in the assets of `from` into those of `to`, and
/// gives the names that could not be brought.
fn bring_files(
    items: &mut [DisplayItem],
    store: &Store,
    from: &Guid,
    to: &Guid,
) -> Result<Vec<String>, EditorError> {
    let mut missing = Vec::new();
    for image in items.iter_mut().flat_map(images) {
        let relative = image.relative_path;
        let Some(name) = image.file_path.as_mut().filter(|_| relative) else {
            continue;
        };
        let source = store.dir().assets(from).join(name.as_str());
        // A name with a path in it could reach outside the assets.
        let plain = Path::new(name.as_str()).file_name() == Some(name.as_str().as_ref());
        if plain && source.is_file() {
            *name = store.add_asset(to, &source)?;
        } else {
            missing.push(name.clone());
        }
    }
    Ok(missing)
}

impl EditSession {
    /// Copies what is selected; `None` with nothing selected.
    pub fn copy(&self) -> Option<Clipping> {
        let roots = self.selected_roots();
        let found = roots.iter().filter_map(|id| self.tree.find(*id));
        let list = DisplayItems {
            items: found.map(Node::to_item).collect(),
            format: self.format.clone(),
        };
        (!list.items.is_empty()).then(|| Clipping {
            source: self.profile.guid,
            xml: write_display_items(&list),
        })
    }

    /// Adds what was copied, 10 pixels from where it was, where new items go, and
    /// selects it. Gives the names of the image files that could not be brought from
    /// another profile.
    pub fn paste(
        &mut self,
        clipping: &Clipping,
        store: &Store,
    ) -> Result<Vec<String>, EditorError> {
        let mut list = read_display_items(&clipping.xml)?;
        list.normalize();
        let missing = if clipping.source == self.profile.guid {
            Vec::new()
        } else {
            bring_files(&mut list.items, store, &clipping.source, &self.profile.guid)?
        };
        let selected = self.first_selected();
        let pasted = self.change(None, |tree, ids| {
            let group = target_group(tree, selected);
            let mut pasted = Vec::new();
            for item in list.items {
                let mut node = Node::new(item, ids);
                offset(&mut node, COPY_OFFSET, COPY_OFFSET);
                pasted.push(node.id);
                let list = group.filter(|_| !node.is_group());
                tree.container_mut(list).push(node);
                list.into_iter().for_each(|id| tree.expand(id));
            }
            pasted
        });
        self.select_all_of(&pasted);
        Ok(missing)
    }
}
