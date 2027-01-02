use std::{collections::HashMap, time::Duration, vec};

use amane::{
    Animation, Center, Color, Cursor::Pointer, Full, Monitor, Rectangle, Row, Service,
    Size::Parent, Start, Text, Widget, Workspace, Workspaces,
};

use crate::{
    motion::{self, quick},
    theme::{self, Theme},
};

const SLOT: f32 = 14.0;
const SLOT_GAP: f32 = 2.0;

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

    items.push(Box::new(strip(&own, theme)));

    Row::new(items)
        .height(Parent)
        .gap(10.0)
        .justify(Start)
        .align(Center)
}

fn strip(workspaces: &[&Workspace], theme: &Theme) -> Row {
    let mut slots: Vec<Box<dyn Widget>> = Vec::new();

    for (_, workspace) in workspaces.iter().enumerate() {
        slots.push(Box::new(slot(workspace, theme)));
    }

    Row::new(slots).gap(SLOT_GAP).align(Center)
}

fn slot(workspace: &Workspace, theme: &Theme) -> Rectangle {
    let anim = SlotAnimation::read();
    let id = workspace.id();

    let color = match anim.colors.get(&id) {
        Some(a) => a.value(),
        None => Color::TRANSPARENT,
    };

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

    let wanted_width = if workspace.focused() || workspace.urgent() {
        SLOT * 2.5
    } else if workspace.active() {
        SLOT * 2.0
    } else {
        SLOT
    };

    Rectangle::new()
        .width(quick::follow(
            &format!("bar:workspaces:{}", workspace.id()),
            wanted_width,
            motion::FAST_SPATIAL,
        ))
        .height(SLOT)
        .cursor(Pointer)
        .on_click(move |_| Workspaces::focus(id))
        .align_child(Center, Center)
        .child(mark)
}

struct SlotAnimation {
    colors: HashMap<i64, Animation<Color>>,
}

impl Service for SlotAnimation {
    fn new() -> Self {
        let theme = theme::current();

        let mut c = HashMap::new();

        for workspace in Workspaces::read().list() {
            c.insert(workspace.id(), Animation::new(theme.secondary_text));
        }

        Self { colors: c }
    }

    fn interval() -> Duration {
        let workspaces = Workspaces::read();

        let theme = theme::current();
        let mut anims = Self::write();

        for workspace in workspaces.list() {
            if !anims.colors.contains_key(&workspace.id()) {
                anims
                    .colors
                    .insert(workspace.id(), Animation::new(theme.secondary_text));
            }

            if workspace.urgent() {
                if let Some(val) = anims.colors.get_mut(&workspace.id()) {
                    val.to(theme.status_err);
                };
            } else if workspace.focused() {
                if let Some(val) = anims.colors.get_mut(&workspace.id()) {
                    val.to(theme.primary);
                };
            } else if workspace.active() {
                if let Some(val) = anims.colors.get_mut(&workspace.id()) {
                    val.to(theme.text);
                };
            } else {
                if let Some(val) = anims.colors.get_mut(&workspace.id()) {
                    val.to(theme.secondary_text);
                };
            }
        }

        Duration::from_millis(1)
    }
}
