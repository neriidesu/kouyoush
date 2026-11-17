use std::{collections::HashMap, time::Duration};

use amane::{
    Animation, Button, Center, Color, Column, Full, Image,
    Justify::{SpaceAround, SpaceBetween},
    Media, MediaPlayer, Point, Pointer, Rectangle, Row, Service,
    Size::Parent,
    Stack, Text, Widget, children,
};

use crate::{
    art, fonts,
    media_extended::{LoopState, MediaExtended},
    overlay::{Overlay, control_center::player},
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

const SWITCH_DISTANCE: f32 = 100.0;

// with several players open, a switch arrow sits on either side of the card
const ARROW_WIDTH: f32 = 30.0;
const ARROW_INSET: f32 = CARD_WIDTH / 2.0 - ARROW_WIDTH;

const PREVIOUS_PLAYER_ICON: &str = "󰁍";
const NEXT_PLAYER_ICON: &str = "󰁔";

pub fn view(overlay: &Overlay, theme: &Theme) -> Stack {
    let media = Media::read();
    let media_extended = MediaExtended::read();

    let player = player::shown(&media, overlay);

    let several = media.players().len() > 1;
    let switch = overlay.player_switch.value();

    let card_height = 500.0;

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    items.push(Box::new(cover(player, theme)));
    items.push(Box::new(State::read().title_text.view()));
    items.push(Box::new(State::read().info_text.view()));
    items.push(Box::new(
        Rectangle::new()
            .width(Parent)
            .height(1.0)
            .fill(theme.primary),
    ));

    if let Some(player) = player {
        items.push(Box::new(progress(
            theme,
            player.position(),
            player.length(),
        )));
        items.push(Box::new(buttons(
            player.playing(),
            media_extended.shuffle(),
            media_extended.loop_state(),
        )));
    }

    let column = Column::new(items)
        .width(Parent)
        .height(Parent)
        .align(Center)
        .justify(SpaceAround)
        .gap(GAP);

    let content = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .child(column)
        .translate(switch * SWITCH_DISTANCE, 0.0);

    let card = Rectangle::new()
        .width(CARD_WIDTH)
        .height(card_height)
        .fill(theme.surface)
        .radius(CARD_RADIUS)
        .padding(CARD_PADDING)
        .child(content)
        .clip();

    let mut layers: Vec<Box<dyn Widget>> = vec![Box::new(card)];

    if several {
        layers.push(Box::new(arrow(theme, ARROW_WIDTH, -1, ARROW_INSET)));
        layers.push(Box::new(arrow(
            theme,
            ARROW_WIDTH,
            1,
            CARD_WIDTH - ARROW_INSET - ARROW_WIDTH,
        )));
    };

    Stack::new(layers).width(CARD_WIDTH).height(card_height)
}

fn arrow(theme: &Theme, height: f32, direction: i32, x: f32) -> Rectangle {
    let icon = if direction < 0 {
        PREVIOUS_PLAYER_ICON
    } else {
        NEXT_PLAYER_ICON
    };

    Rectangle::new()
        .width(ARROW_WIDTH)
        .height(height)
        .radius(12.0)
        .translate(x, -8.0)
        .cursor(Pointer)
        .on_click(move |_| player::switch(direction))
        .align_child(Center, Center)
        .child(
            Text::new(icon)
                .size(16.0)
                .font(fonts::NERD)
                .tight()
                .color(theme.text),
        )
}

fn cover(player: Option<&MediaPlayer>, theme: &Theme) -> Rectangle {
    let url = player.map_or("", MediaPlayer::art_url);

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
    let player = player::shown(&media, &Overlay::read());

    let pos = (point.x / width).clamp(0.0, 1.0);

    let pos = (pos * length as f32) as u64;
    if let Some(player) = player {
        MediaExtended::set_pos(player, pos);
    }
}

fn format_time(duration: &Duration) -> String {
    let seconds = duration.as_secs();
    let minutes = seconds / 60;
    let seconds = seconds - (minutes * 60);

    format!("{}:{:02}", minutes, seconds)
}

fn buttons(is_playing: bool, shuffle: bool, loop_state: LoopState) -> Row {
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

    items.push(Box::new(button(0, shuffle_string, |_| {
        MediaExtended::toggle_shuffle()
    })));
    items.push(Box::new(button(1, String::from("󰒮"), |_| {
        MediaExtended::previous();
    })));
    items.push(Box::new(button(2, play_string, |_| {
        MediaExtended::play_pause()
    })));
    items.push(Box::new(button(3, String::from("󰒭"), |_| {
        MediaExtended::next()
    })));
    items.push(Box::new(button(4, loop_string, |_| {
        MediaExtended::next_loop_state()
    })));

    Row::new(items).width(Parent).justify(Center)
}

fn button<T: Fn(Button) + 'static>(index: u8, icon: String, on_click: T) -> Rectangle {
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

#[derive(Default)]
struct State {
    song_title: String,
    info_line: String,
    title_text: ScrollingText,
    info_text: ScrollingText,
    update: u8,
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
        let media_extended = MediaExtended::read();
        let theme = theme::current();

        let overlay = Overlay::read();
        let player = player::shown(&media, &overlay);

        let (title, artist) = match player {
            Some(player) if !player.title().is_empty() => (player.title(), player.artist()),
            _ => ("Nothing playing", "Open Spotify or another media player"),
        };

        let album = media_extended.current_album();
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
                18.0,
                700.into(),
                20.0,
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

pub fn ipc(arguments: &[String]) -> String {
    let command = arguments.first().map(String::as_str).unwrap_or("");

    // let mut overlay = Overlay::write();

    let response = match command {
        "playpause" => {
            MediaExtended::play_pause();
            String::new()
        }
        "volup" => MediaExtended::volup(),
        "voldown" => MediaExtended::voldown(),
        "prev" => {
            MediaExtended::previous();
            String::new()
        }
        "next" => {
            MediaExtended::next();
            String::new()
        }
        _ => help(),
    };

    if response.is_empty() {
        String::from("ok")
    } else {
        response
    }
}
fn help() -> String {
    String::from(
        "紅葉sh -> media:
        playpause
        prev
        next
        volup
        voldown
    ",
    )
}
