//! Lists written as `a! b~ G[c d@10,0]`, built into sessions and written back.

use ip_editor::{EditSession, ItemId, Node, base_mut};
use ip_model::{
    BarItem, CalendarItem, ClockItem, DisplayItem, DisplayItems, DonutItem, GaugeItem, GraphItem,
    GroupItem, GuideItem, HttpImageItem, ImageItem, Profile, SensorImageItem, SensorItem,
    ShapeItem, TableSensorItem, TextItem,
};

/// The profile of the oracle.
pub fn profile() -> Profile {
    Profile {
        font: "Segoe UI".to_owned(),
        font_size: 33,
        color: "#FF112233".to_owned(),
        width: 801,
        height: 480,
        ..Profile::default()
    }
}

fn kind(kind: &str) -> DisplayItem {
    match kind {
        "text" => DisplayItem::Text(TextItem::default()),
        "sensor" => DisplayItem::Sensor(SensorItem::default()),
        "table" => DisplayItem::TableSensor(TableSensorItem::default()),
        "clock" => DisplayItem::Clock(ClockItem::default()),
        "calendar" => DisplayItem::Calendar(CalendarItem::default()),
        "image" => DisplayItem::Image(ImageItem::default()),
        "http" => DisplayItem::HttpImage(HttpImageItem::default()),
        "sensorimage" => DisplayItem::SensorImage(SensorImageItem::default()),
        "graph" => DisplayItem::Graph(GraphItem::default()),
        "bar" => DisplayItem::Bar(BarItem::default()),
        "donut" => DisplayItem::Donut(DonutItem::default()),
        "gauge" => DisplayItem::Gauge(GaugeItem::default()),
        "guide" => DisplayItem::Guide(GuideItem::default()),
        _ => DisplayItem::Shape(ShapeItem {
            width: 10,
            height: 10,
            ..ShapeItem::default()
        }),
    }
}

/// One item from a word such as `name!~@3,4` or `name:graph`.
pub fn item(word: &str, group: bool) -> DisplayItem {
    let (head, position) = word.split_once('@').unwrap_or((word, "0,0"));
    let (name, class) = head.split_once(':').unwrap_or((head, "shape"));
    let mut item = if group {
        DisplayItem::Group(GroupItem::default())
    } else {
        kind(class)
    };
    let base = base_mut(&mut item).unwrap();
    base.name = name.trim_end_matches(['!', '~']).replace('_', " ");
    base.hidden = head.contains('~');
    base.is_locked = head.contains('!');
    let (x, y) = position.split_once(',').unwrap();
    (base.x, base.y) = (x.parse().unwrap(), y.parse().unwrap());
    item
}

fn list(text: &str, at: &mut usize) -> Vec<DisplayItem> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    while *at < bytes.len() && bytes[*at] != b']' {
        if bytes[*at] == b' ' {
            *at += 1;
            continue;
        }
        let start = *at;
        while *at < bytes.len() && !b" []".contains(&bytes[*at]) {
            *at += 1;
        }
        let group = bytes.get(*at) == Some(&b'[');
        let mut built = item(&text[start..*at], group);
        if let DisplayItem::Group(of) = &mut built {
            *at += 1;
            of.items = list(text, at);
            *at += 1;
        }
        found.push(built);
    }
    found
}

/// The items of a short form.
pub fn items(text: &str) -> DisplayItems {
    DisplayItems {
        items: list(text, &mut 0),
        ..DisplayItems::default()
    }
}

/// A session over a short form.
pub fn session(text: &str) -> EditSession {
    EditSession::new(profile(), items(text))
}

fn written(session: &EditSession, nodes: &[Node], covered: bool) -> String {
    let word = |node: &Node| {
        let base = node.item().base().unwrap();
        let mut text = base.name.replace(' ', "_");
        let selected = session.is_selected(node.id());
        for (mark, on) in [("!", base.is_locked), ("~", base.hidden)] {
            text.push_str(if on { mark } else { "" });
        }
        text.push_str(if selected && !covered { "*" } else { "" });
        if (base.x, base.y) != (0, 0) {
            text.push_str(&format!("@{},{}", base.x, base.y));
        }
        if matches!(node.item(), DisplayItem::Group(_)) {
            let inside = written(session, node.children(), covered || selected);
            text.push_str(&format!("[{inside}]"));
        }
        text
    };
    nodes.iter().map(word).collect::<Vec<_>>().join(" ")
}

/// The list with `*` on what an operation would act on.
pub fn dump(session: &EditSession) -> String {
    written(session, session.nodes(), false)
}

/// The list without any mark of the selection.
pub fn tree(session: &EditSession) -> String {
    dump(session).replace('*', "")
}

fn search<'a>(nodes: &'a [Node], name: &str) -> Option<&'a Node> {
    nodes.iter().find_map(|node| {
        let here = node.item().base().is_some_and(|base| base.name == name);
        if here {
            Some(node)
        } else {
            search(node.children(), name)
        }
    })
}

/// The node called `name`.
pub fn named<'a>(session: &'a EditSession, name: &str) -> &'a Node {
    search(session.nodes(), &name.replace('_', " ")).unwrap()
}

/// The identifier of the item called `name`.
pub fn id(session: &EditSession, name: &str) -> ItemId {
    named(session, name).id()
}

/// Selects exactly the named items, comma separated; `-` for none.
pub fn select(session: &mut EditSession, names: &str) {
    session.clear_selection();
    for name in names.split(',').filter(|name| *name != "-") {
        let id = id(session, name);
        session.add_to_selection(id);
    }
}
