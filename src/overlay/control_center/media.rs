use std::{collections::HashMap, time::Duration};

use amane::{
    Animation, Button, Center, Color, Column, Full, Image,
    Justify::{SpaceAround, SpaceBetween},
    Media, Point, Pointer, Rectangle, Row, Service,
    Size::Parent,
    Stack, Text, Widget, children,
};

use crate::{
    art,
    media_extended::{LoopState, MediaExtended},
    theme::{self, Theme},
    widgets::scrolling_text::ScrollingText,
};

use super::{CARD_PADDING, CARD_RADIUS};

const COVER_ART_SIZE: f32 = 300.0 - CARD_PADDING * 2.0;
const GAP: f32 = 12.0;
const SCROLL_SPEED: f32 = 50.0;
const TEXT_MAX_WIDTH: f32 = 250.0;
const CARD_WIDTH: f32 = 300.0;
const BUTTON_SIZE: f32 = 50.0;

pub fn view(theme: &Theme) -> Rectangle {
    let media = Media::read();
    let media_extended = MediaExtended::read();

    let card_height = 500.0;

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(cover(media.art_url(), theme)));
    items.push(Box::new(State::read().title_text.view(theme)));
    items.push(Box::new(State::read().info_text.view(theme)));
    items.push(Box::new(
        Rectangle::new()
            .width(Parent)
            .height(1.0)
            .fill(theme.primary),
    ));
    items.push(Box::new(progress(theme, media.position(), media.length())));
    items.push(Box::new(buttons(
        theme,
        media.playing(),
        media_extended.shuffle(),
        media_extended.loop_state(),
    )));

    let content = Column::new(items)
        .width(Parent)
        .height(Parent)
        .align(Center)
        .justify(SpaceAround)
        .gap(GAP);

    Rectangle::new()
        .width(CARD_WIDTH)
        .height(card_height)
        .fill(theme.surface)
        .radius(CARD_RADIUS)
        .padding(CARD_PADDING)
        .child(content)
        .clip()
}

fn cover(url: &str, theme: &Theme) -> Rectangle {
    let slot = Rectangle::new()
        .width(COVER_ART_SIZE)
        .height(COVER_ART_SIZE)
        .radius(CARD_RADIUS)
        .fill(theme.tertiary)
        .clip();

    if let Some(path) = art::path(url)
        && Image::loaded(&path)
    {
        let pixels = COVER_ART_SIZE as u32;

        return slot.fill(Image::cover(path).thumbnail(pixels, pixels));
    }

    slot
}

fn progress(theme: &Theme, pos: Duration, length: Duration) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let progress = pos.as_secs_f32() / length.as_secs_f32();

    let secs = length.as_secs();

    let bar = Stack::new(children![
        Rectangle::new()
            .width(CARD_WIDTH * 0.6)
            .height(Parent)
            .fill(theme.surface_variant)
            .radius(Full)
            .clip()
            .child(
                Rectangle::new()
                    .width(CARD_WIDTH * 0.6 * progress)
                    .height(Parent)
                    .fill(theme.primary),
            ),
        Rectangle::new()
            .width(CARD_WIDTH * 0.6)
            .height(Parent)
            .cursor(Pointer)
            .on_drag(move |point| seek(point, CARD_WIDTH * 0.6, secs))
    ]);

    items.push(Box::new(
        Text::new(format_time(&pos))
            .color(theme.secondary_text)
            .size(12.0),
    ));
    items.push(Box::new(bar));
    items.push(Box::new(
        Text::new(format_time(&length))
            .color(theme.secondary_text)
            .size(12.0),
    ));

    Row::new(items)
        .width(Parent)
        .height(12.0)
        .justify(SpaceBetween)
        .align(Center)
}

fn seek(point: Point, width: f32, length: u64) {
    let media = Media::read();

    let pos = (point.x / width).clamp(0.0, 1.0);

    let pos = (pos * length as f32) as u64;
    if let Some(player) = media.active() {
        MediaExtended::set_pos(player, pos);
    }
}

fn format_time(duration: &Duration) -> String {
    let seconds = duration.as_secs();
    let minutes = seconds / 60;
    let seconds = seconds - (minutes * 60);

    format!("{}:{:02}", minutes, seconds)
}

fn buttons(theme: &Theme, is_playing: bool, shuffle: bool, loop_state: LoopState) -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let shuffle_string = if shuffle {
        String::from("󰒝")
    } else {
        String::from("󰒞")
    };

    let play_string = if is_playing {
        String::from("󰏤")
    } else {
        String::from("󰐊")
    };

    let loop_string = match loop_state {
        LoopState::None => String::from("󰑗"),
        LoopState::Playlist => String::from("󰑖"),
        LoopState::Track => String::from("󰑘"),
    };

    items.push(Box::new(button(theme, 0, shuffle_string, |_| {
        MediaExtended::toggle_shuffle()
    })));
    items.push(Box::new(button(theme, 1, String::from("󰒮"), |_| {
        Media::previous()
    })));
    items.push(Box::new(button(theme, 2, play_string, |_| {
        Media::play_pause()
    })));
    items.push(Box::new(button(theme, 3, String::from("󰒭"), |_| {
        Media::next()
    })));
    items.push(Box::new(button(theme, 4, loop_string, |_| {
        MediaExtended::next_loop_state()
    })));

    Row::new(items).width(Parent).justify(Center)
}

fn button<T: Fn(Button) + 'static>(
    theme: &Theme,
    index: u8,
    icon: String,
    on_click: T,
) -> Rectangle {
    let anim = ButtonAnimation::read();

    Rectangle::new()
        .width(BUTTON_SIZE)
        .height(BUTTON_SIZE)
        .radius(8.0)
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(BUTTON_SIZE)
                .color(anim.colors[&index].value())
                .tight(),
        )
        .cursor(Pointer)
        .on_click(on_click)
        .on_hover(move |inside| button_hover(inside, index))
}

fn button_hover(inside: bool, index: u8) {
    let theme = theme::current();

    if inside {
        if let Some(val) = ButtonAnimation::write().colors.get_mut(&index) {
            val.to(theme.primary);
        };
    } else {
        if let Some(val) = ButtonAnimation::write().colors.get_mut(&index) {
            val.to(theme.text);
        };
    }
}

struct ButtonAnimation {
    colors: HashMap<u8, Animation<Color>>,
}

impl Service for ButtonAnimation {
    fn new() -> Self {
        let theme = theme::current();

        let mut m: HashMap<u8, Animation<Color>> = HashMap::new();

        for u in 0..=5 {
            m.insert(u, Animation::new(theme.text));
        }

        Self { colors: m }
    }

    fn listen() {}
}

struct State {
    song_title: String,
    info_line: String,
    title_text: ScrollingText,
    info_text: ScrollingText,
}

impl Service for State {
    fn new() -> Self {
        let media = Media::read();
        let media_extended = MediaExtended::read();
        let theme = theme::current();

        let album = media_extended.current_album();
        let artist = media.artist();
        let new_line = if album != "" {
            format!("{}・{}", artist, album)
        } else {
            format!("{}", artist)
        };

        let title = ScrollingText::new(
            media.title(),
            theme.text,
            18.0,
            700.into(),
            20.0,
            TEXT_MAX_WIDTH,
            SCROLL_SPEED,
            1.0,
        );

        let info = ScrollingText::new(
            &new_line,
            theme.secondary_text,
            12.0,
            400.into(),
            20.0,
            TEXT_MAX_WIDTH,
            SCROLL_SPEED * (12.0 / 18.0),
            1.0,
        );

        Self {
            song_title: String::from(""),
            info_line: String::from(""),
            title_text: title,
            info_text: info,
        }
    }

    fn interval() -> std::time::Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let media = Media::read();
        let media_extended = MediaExtended::read();
        let theme = theme::current();
        let new_title = media.title();

        let album = media_extended.current_album();
        let artist = media.artist();
        let new_line = if album != "" {
            format!("{}・{}", artist, album)
        } else {
            format!("{}", artist)
        };

        if new_title != self.song_title {
            self.song_title = new_title.to_string();
            let title = ScrollingText::new(
                &self.song_title,
                theme.text,
                18.0,
                700.into(),
                20.0,
                TEXT_MAX_WIDTH,
                SCROLL_SPEED,
                1.0,
            );

            self.title_text = title;
            return true;
        }

        if new_line != self.info_line {
            self.info_line = new_line;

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
            return true;
        }

        false
    }
}
