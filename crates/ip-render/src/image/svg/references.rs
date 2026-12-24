//! The elements another one names, as `usvg` will find them: in attributes, in the rules
//! of the style sheets and in `style`.

use std::collections::HashMap;

use simplecss::{AttributeOperator, DeclarationTokenizer, PseudoClass, StyleSheet};
use usvg::roxmltree::{Document, Node, NodeId};

/// Looked up once for the element that says it.
const OWN: [&str; 3] = ["mask", "clip-path", "filter"];
/// Inherited, so followed once for every shape that takes them.
const PAINTS: [&str; 5] = ["fill", "stroke", "marker-start", "marker-mid", "marker-end"];
/// The first slot of a marker in [`Declared`].
const MARKERS: usize = 5;

/// How `usvg` follows a name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// `href`: the target takes the place of, or completes, the element.
    Link,
    /// A mask is also written twice by every mask that holds it.
    Mask,
    Other,
    Paint,
}

/// The value of each property of an element, and whether it is marked important.
type Declared = [Option<(String, bool)>; 8];

fn declare(found: &mut Declared, name: &str, value: &str, important: bool) {
    if name == "marker" {
        for name in &PAINTS[2..] {
            declare(found, name, value, important);
        }
        return;
    }
    let names = OWN.iter().chain(&PAINTS);
    for (slot, _) in found.iter_mut().zip(names).filter(|(_, n)| **n == name) {
        if !slot.as_ref().is_some_and(|(_, important)| *important) {
            *slot = Some((value.to_owned(), important));
        }
    }
}

/// The identifiers named by the `url(#…)` of a value.
fn urls(value: &str) -> impl Iterator<Item = &str> {
    value.split("url(").skip(1).filter_map(|rest| {
        let inside = rest.split(')').next()?;
        let inside = inside.trim().trim_matches(['"', '\'']).trim();
        inside.strip_prefix('#')
    })
}

/// The style sheets of a document, and what each element was found to say.
pub(super) struct Sheet<'a> {
    rules: StyleSheet<'a>,
    declared: HashMap<NodeId, Declared>,
}

impl<'a> Sheet<'a> {
    pub(super) fn read(document: &'a Document<'a>) -> Self {
        let mut rules = StyleSheet::new();
        let styles = document.descendants().filter(|n| n.has_tag_name("style"));
        for style in styles.filter(|n| matches!(n.attribute("type"), None | Some("text/css"))) {
            if let Some(text) = style.text() {
                rules.parse_more(text);
            }
        }
        let declared = HashMap::new();
        Self { rules, declared }
    }

    fn declare_all(rules: &StyleSheet<'_>, node: Node<'_, '_>) -> Declared {
        let mut found = Declared::default();
        for attribute in node.attributes() {
            declare(&mut found, attribute.name(), attribute.value(), false);
        }
        let rules = rules.rules.iter();
        for rule in rules.filter(|rule| rule.selector.matches(&Element(node))) {
            for d in &rule.declarations {
                declare(&mut found, d.name, d.value, d.important);
            }
        }
        for d in DeclarationTokenizer::from(node.attribute("style").unwrap_or_default()) {
            declare(&mut found, d.name, d.value, d.important);
        }
        found
    }

    fn declared(&mut self, node: Node<'_, '_>) -> &Declared {
        let entry = self.declared.entry(node.id());
        entry.or_insert_with(|| Self::declare_all(&self.rules, node))
    }

    /// The value in force: that of the element, or of the closest above it with one.
    fn in_force(&mut self, node: Node<'_, '_>, slot: usize) -> Option<String> {
        let mut at = Some(node);
        while let Some(element) = at {
            match &self.declared(element)[slot] {
                Some((value, _)) if value.trim() != "inherit" => return Some(value.clone()),
                _ => {}
            }
            // What a marker holds takes no marker from above it: `usvg` ends there.
            if slot >= MARKERS && element.has_tag_name("marker") {
                return None;
            }
            at = element.parent_element();
        }
        None
    }

    /// Every identifier `node` names, the links first and the paints last. `painted`
    /// says whether it takes the paints in force on it.
    pub(super) fn of(&mut self, node: Node<'_, '_>, painted: bool) -> Vec<(Kind, String)> {
        let mut named = Vec::new();
        let linking = [
            "use",
            "pattern",
            "linearGradient",
            "radialGradient",
            "filter",
            "feImage",
            "textPath",
            "tref",
        ];
        if linking.contains(&node.tag_name().name()) {
            let links = node.attributes().filter(|a| a.name() == "href");
            let ids = links.filter_map(|a| a.value().trim().strip_prefix('#'));
            named.extend(ids.map(|id| (Kind::Link, id.to_owned())));
        }
        for (slot, name) in OWN.iter().chain(&PAINTS).enumerate() {
            let kind = match *name {
                "mask" => Kind::Mask,
                "clip-path" | "filter" => Kind::Other,
                _ => Kind::Paint,
            };
            let own = self.declared(node)[slot].is_some();
            let looked_up = if kind == Kind::Paint { painted } else { own };
            let value = looked_up.then(|| self.in_force(node, slot)).flatten();
            if let Some(value) = value {
                named.extend(urls(&value).map(|id| (kind, id.to_owned())));
            }
        }
        named
    }
}

/// The matching of selectors, as `usvg` does it.
struct Element<'a, 'input>(Node<'a, 'input>);

impl simplecss::Element for Element<'_, '_> {
    fn parent_element(&self) -> Option<Self> {
        self.0.parent_element().map(Element)
    }

    fn prev_sibling_element(&self) -> Option<Self> {
        self.0.prev_sibling_element().map(Element)
    }

    fn has_local_name(&self, name: &str) -> bool {
        self.0.tag_name().name() == name
    }

    fn attribute_matches(&self, name: &str, operator: AttributeOperator<'_>) -> bool {
        let value = self.0.attribute(name);
        value.is_some_and(|value| operator.matches(value))
    }

    fn pseudo_class_matches(&self, class: PseudoClass<'_>) -> bool {
        matches!(class, PseudoClass::FirstChild) && self.0.prev_sibling_element().is_none()
    }
}
