use amane::{Argument, Bus, Value};

pub(super) const INTERFACE: &str = "com.canonical.dbusmenu";

// a menu deeper than this is a broken program, not a menu
const MAX_DEPTH: usize = 8;

// what a menu entry is, and for the toggles, whether it is on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    Normal,      // normal?
    Separator,   // a line between groups of entries, with no label
    Check(bool), // an entry that is on or off, shown with a tick
    Radio(bool), // one of a group where only one is on, shown with a dot
}

// one line of a tray item's own menu
#[derive(Debug, Clone, PartialEq)]
pub struct MenuEntry {
    id: i32,
    label: String,
    kind: MenuKind,
    enabled: bool,
    children: Vec<MenuEntry>,
}

impl MenuEntry {
    // what Tray::click_menu takes
    pub fn id(&self) -> i32 {
        self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn kind(&self) -> MenuKind {
        self.kind
    }

    // a disabled entry is shown greyed out, and clicking it does nothing
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    // empty unless the entry opens a submenu
    pub fn children(&self) -> &[MenuEntry] {
        &self.children
    }
}

/*
 * the program fills a menu in when it is about to be shown, so it is asked
 * first; the layout comes back as (revision, (id, properties, children)),
 * and the root is only the holder of the entries
 */
pub fn read(owner: &str, path: &str) -> Vec<MenuEntry> {
    let bus = Bus::session();

    bus.call(owner, path, INTERFACE, "AboutToShow", &[Argument::from(0)]);

    let layout = bus.call(
        owner,
        path,
        INTERFACE,
        "GetLayout",
        &[
            Argument::from(0),
            Argument::from(-1),
            Argument::from(Vec::<String>::new()),
        ],
    );

    let [_revision, root] = layout.list() else {
        return Vec::new();
    };

    children(root, 0)
}

// the program does the rest, like running the command or flipping the tick
pub fn click(owner: &str, path: &str, id: i32) {
    let arguments = [
        Argument::from(id),
        Argument::from("clicked"),
        Argument::Variant(Box::new(Argument::from(0))),
        Argument::from(0_u32),
    ];

    Bus::session().call(owner, path, INTERFACE, "Event", &arguments);
}

// a node is (id, properties, children), and each child sits in a variant
fn children(node: &Value, depth: usize) -> Vec<MenuEntry> {
    let [_id, _properties, children] = node.list() else {
        return Vec::new();
    };

    children
        .list()
        .iter()
        .filter_map(|child| entry(child, depth))
        .collect()
}

fn entry(node: &Value, depth: usize) -> Option<MenuEntry> {
    let [id, properties, _children] = node.list() else {
        return None;
    };

    if !flag(properties, "visible", true) {
        return None;
    }

    let kind = if properties.get("type").text() == "separator" {
        MenuKind::Separator
    } else {
        toggle(properties)
    };

    Some(MenuEntry {
        id: id.number() as i32,
        label: label(properties.get("label").text()),
        kind,
        enabled: flag(properties, "enabled", true),
        children: if depth < MAX_DEPTH {
            children(node, depth + 1)
        } else {
            Vec::new()
        },
    })
}

// a missing property means the default, which is not the same as false
fn flag(properties: &Value, name: &str, default: bool) -> bool {
    match properties.get(name) {
        Value::Bool(value) => *value,
        _ => default,
    }
}

// toggle-state is 1 for on, 0 for off, and -1 when it is neither
fn toggle(properties: &Value) -> MenuKind {
    let on = properties.get("toggle-state").number() == 1.0;

    match properties.get("toggle-type").text() {
        "checkmark" => MenuKind::Check(on),
        "radio" => MenuKind::Radio(on),
        _ => MenuKind::Normal,
    }
}

// a single underscore marks the key to press, and a double one is an underscore
fn label(text: &str) -> String {
    let mut label = String::with_capacity(text.len());

    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        if character != '_' {
            label.push(character);

            continue;
        }

        if characters.peek() == Some(&'_') {
            label.push('_');

            characters.next();
        }
    }

    label
}
