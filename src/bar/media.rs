use amane::{
    Arc, Button, Canvas, Center, Color, Cursor::Pointer, Full, Image, Justify::SpaceAround, Media,
    Rectangle, Row, Scroll, Service, Shape, Size::Parent, Stack, Text, Widget, children, shapes,
};

use crate::{
    bar::state::{Bar, fade_target, hover},
    motion::{self, quick},
    services::media_extended::MediaExtended,
    theme::{self, Theme},
    widgets::art,
};

const COVER_ART_SIZE: f32 = 20.0;
const LABEL_SIZE: f32 = 12.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 8.0;

pub fn view(bar: &Bar, theme: &Theme) -> Rectangle {
    let media = Media::read();

    let mut items: Vec<Box<dyn Widget>> = Vec::new();

    let label = format!("{} - {}", media.artist(), media.title());

    let icon = if media.playing() {
        String::from("")
    } else {
        String::from("")
    };

    let progress = media.position().as_secs_f32() / media.length().as_secs_f32();

    items.push(Box::new(cover(media.art_url(), progress, theme)));

    items.push(Box::new(
        Text::new(&label).color(theme.text).size(LABEL_SIZE).elide(),
    ));

    items.push(Box::new(Text::new(icon).color(theme.text).size(16.0)));

    let hover_name = String::from("bar:media");

    let hover_indicator = Rectangle::new()
        .width(Parent)
        .height(COVER_ART_SIZE)
        .fill(theme::mix(
            Color::TRANSPARENT,
            theme::alpha(&theme.primary, 0.5),
            quick::fade("bar:media_hover", fade_target(bar, &hover_name)),
        ))
        .radius(Full);

    let required_width = match Text::new(&label).size(LABEL_SIZE).width() {
        Parent => LABEL_SIZE,
        amane::Size::Fixed(s) => s,
    }
    .clamp(50.0, 325.0)
        + COVER_ART_SIZE
        + 16.0
        + PADDING * 2.0
        + GAP * 2.0;

    let width = quick::follow("bar:media_width", required_width, motion::DEFAULT_EFFECTS);

    Rectangle::new()
        .width(width)
        .height(Parent)
        .align_child(Center, Center)
        .child(Stack::new(children![
            hover_indicator.translate(0.0, COVER_ART_SIZE / 4.0),
            Row::new(items)
                .width(width - PADDING)
                .height(Parent)
                .align(Center)
                .justify(SpaceAround)
                .gap(GAP)
        ]))
        .clip()
        .on_click(clicked)
        .on_hover(move |inside| hover(hover_name.clone(), inside))
        .on_scroll(scroll)
        .cursor(Pointer)
}

fn cover(url: &str, progress: f32, theme: &Theme) -> Rectangle {
    let slot = Rectangle::new()
        .width(COVER_ART_SIZE)
        .height(COVER_ART_SIZE)
        .radius(Full)
        .fill(theme.tertiary)
        .clip();

    let sweep = progress * 360.0;

    let progress = Rectangle::new()
        .width(COVER_ART_SIZE + 4.0)
        .height(COVER_ART_SIZE + 4.0)
        .fill(theme.on_primary)
        .child(
            Canvas::new()
                .width(COVER_ART_SIZE + 4.0)
                .height(COVER_ART_SIZE + 4.0)
                .shapes(shapes![Arc::new().stroke(4.0, theme.primary).sweep(sweep)]),
        );

    if let Some(path) = art::path(url)
        && Image::loaded(&path)
    {
        let pixels = COVER_ART_SIZE as u32;

        return Rectangle::new()
            .width(COVER_ART_SIZE + 4.0)
            .height(COVER_ART_SIZE + 4.0)
            .child(
                Stack::new(children![
                    progress,
                    slot.fill(Image::cover(path).thumbnail(pixels, pixels))
                        .translate(2.0, 2.0),
                ])
                .width(COVER_ART_SIZE + 4.0)
                .height(COVER_ART_SIZE + 4.0),
            )
            .radius(Full)
            .clip();
    }

    Rectangle::new()
        .width(COVER_ART_SIZE + 4.0)
        .height(COVER_ART_SIZE + 4.0)
        .child(slot)
        .align_child(Center, Center)
}

fn clicked(_: Button) {
    Media::play_pause();
}

fn scroll(scroll: Scroll) {
    if let Some(player) = Media::read().active() {
        let volume = MediaExtended::get_volume(player);

        let step = if scroll.y < 0.0 { 0.05 } else { -0.05 };

        let changed = volume + step;

        MediaExtended::set_volume(player, changed);
    };
}
