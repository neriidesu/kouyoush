use std::time::Duration;

use amane::{
    Align::Start, Button, Center, Column, Image, Justify::SpaceAround, Media, Pointer, Rectangle,
    Row, Service, Size::Parent, SpaceBetween, Text, Widget, children,
};

use crate::{
    motion::quick,
    services::media_extended::MediaExtended,
    theme::{self, Theme},
    widgets::{art, scrolling_text::ScrollingText},
};
const CARD_RADIUS: f32 = 8.0;
const CARD_PADDING: f32 = 8.0;
const SCROLL_SPEED: f32 = 50.0;
const GAP: f32 = 4.0;
const HEIGHT: f32 = 150.0;
const WIDTH: f32 = 600.0;
const COVER_SIZE: f32 = HEIGHT - CARD_PADDING * 2.0;
const TEXT_MAX_WIDTH: f32 = WIDTH - CARD_PADDING * 2.0 - COVER_SIZE - GAP;
const BUTTON_SIZE: f32 = 32.0;

pub fn view(theme: &Theme) -> Rectangle {
    let media = Media::read();
    let state = State::read();

    let opacity = if media.players().is_empty() {
        // nothing playing
        0.0
    } else {
        1.0
    };

    let column = Column::new(children![
        state.title_text.view(),
        state.info_text.view(),
        buttons(&state, theme, media.playing())
    ])
    .width(Parent)
    .justify(SpaceAround);

    let row = Row::new(children![cover(&media, theme, COVER_SIZE), column])
        .height(Parent)
        .width(Parent)
        .align(Center)
        .justify(SpaceBetween)
        .gap(GAP);

    Rectangle::new()
        .width(WIDTH)
        .height(HEIGHT)
        .fill(theme.surface)
        .opacity(0.85)
        .radius(CARD_RADIUS)
        .child(row)
        .padding(CARD_PADDING)
        .opacity(opacity)
}

fn cover(media: &Media, theme: &Theme, size: f32) -> Rectangle {
    let url = media.art_url();

    let slot = Rectangle::new()
        .width(size)
        .height(size)
        .radius(CARD_RADIUS)
        .fill(theme.tertiary)
        .clip();

    if let Some(path) = art::path(url)
        && Image::loaded(&path)
    {
        let pixels = size as u32;

        return slot.fill(Image::cover(path).thumbnail(pixels, pixels));
    }

    slot
}

fn buttons(state: &State, theme: &Theme, is_playing: bool) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let play_string = if is_playing {
        String::from("󰏤")
    } else {
        String::from("󰐊")
    };

    items.push(Box::new(button(
        state,
        theme,
        1,
        String::from("󰒮"),
        |_| {
            MediaExtended::previous();
        },
    )));
    items.push(Box::new(button(state, theme, 2, play_string, |_| {
        MediaExtended::play_pause()
    })));
    items.push(Box::new(button(
        state,
        theme,
        3,
        String::from("󰒭"),
        |_| MediaExtended::next(),
    )));

    Row::new(items).width(Parent).justify(Center)
}

fn button<T: Fn(Button) + 'static>(
    state: &State,
    theme: &Theme,
    index: u8,
    icon: String,
    on_click: T,
) -> Rectangle {
    let hover_name = format!("media:{index}");
    let amount = quick::fade(&hover_name, fade_target(state, &hover_name));

    Rectangle::new()
        .width(BUTTON_SIZE)
        .height(BUTTON_SIZE)
        .radius(8.0)
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(BUTTON_SIZE)
                .color(theme::mix(theme.text, theme.primary, amount))
                .tight(),
        )
        .cursor(Pointer)
        .on_click(on_click)
        .on_hover(move |inside| hover(hover_name.clone(), inside))
}

// remembers which control the pointer is on, for hover colors
fn hover(name: String, inside: bool) {
    let mut state = State::write();

    if inside {
        state.hovered = Some(name);
    } else if state.hovered.as_ref() == Some(&name) {
        state.hovered = None;
    }
}

fn hovered(state: &State, name: &str) -> bool {
    state.hovered.as_deref() == Some(name)
}

// where a hover color fades to: 1 while the pointer is on the control
fn fade_target(state: &State, name: &str) -> f32 {
    if hovered(state, name) { 1.0 } else { 0.0 }
}

#[derive(Default)]
struct State {
    song_title: String,
    info_line: String,
    title_text: ScrollingText,
    info_text: ScrollingText,
    update: u8,
    pub hovered: Option<String>,
}

impl Service for State {
    fn new() -> Self {
        let mut state = State::default();

        state.update();

        state
    }

    fn interval() -> std::time::Duration {
        Duration::from_millis(1000)
    }

    fn update(&mut self) -> bool {
        let media = Media::read();
        let theme = theme::current();

        let player = media.active();

        let (title, artist) = match player {
            Some(player) if !player.title().is_empty() => (player.title(), player.artist()),
            _ => ("Nothing playing", "Open Spotify or another media player"),
        };

        let album = media.album();
        let new_line = if album != "" {
            format!("{}・{}", artist, album)
        } else {
            format!("{}", artist)
        };

        let changed = title != self.song_title || new_line != self.info_line;

        self.song_title = title.to_string();
        self.info_line = new_line;

        if changed || self.update == 0 {
            let title = ScrollingText::new(
                &self.song_title,
                theme.text,
                24.0,
                700.into(),
                32.0,
                TEXT_MAX_WIDTH,
                SCROLL_SPEED,
                1.0,
            );
            self.title_text = title;

            let info = ScrollingText::new(
                &self.info_line,
                theme.secondary_text,
                12.0,
                400.into(),
                20.0,
                TEXT_MAX_WIDTH,
                SCROLL_SPEED * (12.0 / 18.0),
                1.0,
            );
            self.info_text = info;
        }

        self.update = 1;

        changed
    }
}
