use std::{collections::HashMap, str::FromStr, time::Duration, vec};

use amane::{
    Animation, Center, Color, Cursor::Pointer, Fill::Mask, Full, Monitor, Rectangle, Row, Service,
    Size::Parent, Start, Text, Weight::Bold, Widget, Workspace, Workspaces,
};

use crate::{
    bar::commons::label,
    theme::{self, Theme},
};

const SLOT: f32 = 14.0;
const SLOT_GAP: f32 = 2.0;
const MAX_WORKSPACES: u32 = 10;

pub fn view(monitor: &Monitor, theme: &Theme) -> Row {
    let workspaces = Workspaces::read();

    let mut own: Vec<&Workspace> = Vec::new();

    // each bar only shows the workspaces of its own monitor
    for workspace in workspaces.list() {
        if workspace.output() == Some(monitor.name.as_str()) {
            own.push(workspace);
        }
    }

    own.sort_by_key(|workspace| workspace.index());

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(strip(monitor, &own, theme)));

    Row::new(items)
        .height(Parent)
        .gap(10.0)
        .justify(Start)
        .align(Center)
}

fn strip(monitor: &Monitor, workspaces: &[&Workspace], theme: &Theme) -> Row {
    let mut slots: Vec<Box<dyn Widget>> = Vec::new();

    for (position, workspace) in workspaces.iter().enumerate() {
        slots.push(Box::new(slot(workspace, theme)));
    }

    Row::new(slots).gap(SLOT_GAP).align(Center)
}

fn slot(workspace: &Workspace, theme: &Theme) -> Rectangle {
    let anim = SlotAnimation::read();
    let id = workspace.id();

    let color = anim.colors[&workspace.index()].value();

    let mark = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(color)
        .radius(Full)
        .child(
            Row::new(vec![Box::new(
                Text::new(workspace.name().unwrap_or(&workspace.index().to_string()))
                    .size(8.0)
                    .color(theme.background),
            )])
            .width(Parent)
            .height(Parent)
            .align(Center)
            .justify(Center),
        );

    Rectangle::new()
        .width(anim.widths[&workspace.index()].value())
        .height(SLOT)
        .cursor(Pointer)
        .on_click(move |_| Workspaces::focus(id))
        .align_child(Center, Center)
        .child(mark)
}

struct SlotAnimation {
    widths: HashMap<u32, Animation>,
    colors: HashMap<u32, Animation<Color>>,
}

impl Service for SlotAnimation {
    fn new() -> Self {
        let theme = theme::current();

        let mut w = HashMap::new();
        let mut c = HashMap::new();

        for u in 1..=MAX_WORKSPACES + 1 {
            w.insert(u, Animation::new(SLOT));
            c.insert(u, Animation::new(theme.secondary_text));
        }

        Self {
            widths: w,
            colors: c,
        }
    }

    fn interval() -> Duration {
        let workspaces = Workspaces::read();

        let theme = theme::current();
        let mut anims = Self::write();

        for workspace in workspaces.list() {
            if workspace.urgent() {
                if let Some(val) = anims.colors.get_mut(&workspace.index()) {
                    val.to(theme.status_err);
                };
            } else if workspace.focused() {
                if let Some(val) = anims.widths.get_mut(&workspace.index()) {
                    val.to(SLOT * 2.5);
                };
                if let Some(val) = anims.colors.get_mut(&workspace.index()) {
                    val.to(theme.primary);
                };
            } else if workspace.active() {
                if let Some(val) = anims.widths.get_mut(&workspace.index()) {
                    val.to(SLOT * 2.0);
                };
                if let Some(val) = anims.colors.get_mut(&workspace.index()) {
                    val.to(theme.text);
                };
            } else {
                if let Some(val) = anims.widths.get_mut(&workspace.index()) {
                    val.to(SLOT);
                };
                if let Some(val) = anims.colors.get_mut(&workspace.index()) {
                    val.to(theme.secondary_text);
                };
            }
        }

        Duration::from_millis(1)
    }
}
