use std::time::Duration;

use amane::{
    Animation, Button, Center, Cursor::Pointer, Image, Justify::SpaceEvenly, Media, Rectangle, Row,
    Scroll, Service, Size::Parent, Stack, Text, Widget, children,
};

use crate::{art, media_extended::MediaExtended, theme::Theme};

const COVER_ART_SIZE: f32 = 20.0;
const LABEL_SIZE: f32 = 12.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 8.0;

/* TODO: Song progress around cover art???
* idea for implementation:
* stack canvas rect behind cover, clip rect
* progress = canvas circle sweep?
*/

pub fn view(theme: &Theme) -> Rectangle {
    let media = Media::read();

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let label = format!("{} - {}", media.artist(), media.title());

    let icon = if media.playing() {
        String::from("")
    } else {
        String::from("")
    };

    items.push(Box::new(cover(media.art_url(), theme)));

    items.push(Box::new(
        Text::new(label).color(theme.text).size(LABEL_SIZE).elide(),
    ));

    items.push(Box::new(Text::new(icon).color(theme.text).size(16.0)));

    let hover_indicator = Rectangle::new()
        .width(Parent)
        .height(COVER_ART_SIZE)
        .fill(theme.primary)
        .opacity(Anim::read().hover_opacity.value())
        .radius(4.0);

    Rectangle::new()
        .width(Anim::read().width.value())
        .height(Parent)
        .align_child(Center, Center)
        .child(Stack::new(children![
            hover_indicator.translate(0.0, COVER_ART_SIZE / 4.0),
            Row::new(items)
                .width(Parent)
                .height(Parent)
                .align(Center)
                .justify(SpaceEvenly)
                .gap(GAP)
        ]))
        .clip()
        .on_click(clicked)
        .on_hover(hover)
        .on_scroll(scroll)
        .cursor(Pointer)
}

fn cover(url: &str, theme: &Theme) -> Rectangle {
    let slot = Rectangle::new()
        .width(COVER_ART_SIZE)
        .height(COVER_ART_SIZE)
        .radius(COVER_ART_SIZE / 4.0)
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

fn clicked(_: Button) {
    Media::play_pause();
}

fn hover(hover: bool) {
    if hover {
        Anim::write().hover_opacity.to(0.5);
    } else {
        Anim::write().hover_opacity.to(0.0);
    }
}

fn scroll(scroll: Scroll) {
    if let Some(player) = Media::read().active() {
        let volume = MediaExtended::get_volume(player);

        let step = if scroll.y < 0.0 { 0.05 } else { -0.05 };

        let changed = (volume + step);

        MediaExtended::set_volume(player, changed);
    };
}

struct Anim {
    width: Animation,
    hover_opacity: Animation,
}

impl Service for Anim {
    fn new() -> Self {
        Self {
            width: Animation::new(100.0),
            hover_opacity: Animation::new(0.0),
        }
    }

    fn interval() -> std::time::Duration {
        let media = Media::read();

        let label = format!("{} - {}", media.artist(), media.title());

        let required_width = match Text::new(&label).size(LABEL_SIZE).width() {
            Parent => LABEL_SIZE,
            amane::Size::Fixed(s) => s,
        }
        .clamp(50.0, 300.0)
            + COVER_ART_SIZE
            + PADDING * 2.0
            + GAP * 2.0;

        Anim::write().width.to(required_width);

        Duration::from_millis(1)
    }
}
