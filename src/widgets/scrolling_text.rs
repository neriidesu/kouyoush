use std::time::Instant;

use amane::{
    Align::{Center, Start},
    Color, Rectangle, Text, Weight, Widget,
};

pub struct ScrollingText {
    content: String,
    color: Color,
    size: f32,
    weight: Weight,
    height: f32,
    max_width: f32,
    scroll_speed: f32,
    wait_time: f32,
    start: Instant,
}

impl Default for ScrollingText {
    fn default() -> Self {
        Self {
            content: Default::default(),
            color: Color::TRANSPARENT,
            size: Default::default(),
            weight: Default::default(),
            height: Default::default(),
            max_width: Default::default(),
            scroll_speed: Default::default(),
            wait_time: Default::default(),
            start: Instant::now(),
        }
    }
}

impl ScrollingText {
    pub fn new(
        content: &str,
        color: Color,
        size: f32,
        weight: Weight,
        height: f32,
        max_width: f32,
        scroll_speed: f32,
        wait_time: f32,
    ) -> Self {
        Self {
            content: content.to_string(),
            color,
            size,
            weight,
            height,
            max_width,
            scroll_speed,
            wait_time,
            start: Instant::now(),
        }
    }

    pub fn view(&self) -> Rectangle {
        let text = Text::new(self.content.clone())
            .color(self.color)
            .size(self.size)
            .weight(self.weight);

        let text_width = match text.width() {
            amane::Size::Parent => self.max_width,
            amane::Size::Fixed(w) => w,
        };

        if text_width > self.max_width {
            let seconds = self.start.elapsed().as_secs_f32();

            dbg!(self.start);

            let max_x = text_width - self.max_width;

            let scroll_length = max_x + self.wait_time * self.scroll_speed * 2.0;

            let times = (seconds * self.scroll_speed / scroll_length).floor();

            let direction = (-1.0 as f32).powf(times);

            let x = if direction < 0.0 {
                -seconds * self.scroll_speed + (scroll_length * times) + scroll_length
                    - (self.wait_time * self.scroll_speed)
            } else {
                seconds * self.scroll_speed
                    - (scroll_length * times)
                    - (self.wait_time * self.scroll_speed)
            }
            .clamp(0.0, max_x);

            if text_width > self.max_width {
                amane::request_frame();

                return Rectangle::new()
                    .width(self.max_width)
                    .height(self.height)
                    .clip()
                    .align_child(Start, Center)
                    .child(
                        Rectangle::new()
                            .width(text_width)
                            .height(self.height)
                            .child(text)
                            .translate(-x, 0.0),
                    );
            }
        }

        Rectangle::new()
            .width(self.max_width)
            .height(self.height)
            .clip()
            .align_child(Center, Center)
            .child(text)
    }
}
