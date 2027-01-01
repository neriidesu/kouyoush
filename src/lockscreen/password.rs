use std::env;
use std::thread;

use amane::{
    Center, Color, Column, Image, Lock, Padding, Rectangle, Service, Start, Text, TextInput,
    Weight, children,
};

use crate::fonts;
use crate::lockscreen::curtain;
use crate::theme::Theme;

pub const HEIGHT: f32 = 190.0;

const FIELD_WIDTH: f32 = 360.0;
const FIELD_HEIGHT: f32 = 50.0;

// the text input's name, which keeps what was typed between redraws
const INPUT: &str = "lock-password";

// whether anything is typed, which wakes the lock screen's password block
#[derive(Default)]
pub struct Typing {
    pub typing: bool,
}

impl Service for Typing {
    fn new() -> Self {
        Self::default()
    }

    // it only changes through input
    fn listen() {}
}

// the avatar, the user's name, the password field and what pam said
pub fn view(lock: &Lock, theme: &Theme) -> Column {
    let name = Text::new(env::var("USER").unwrap_or_default())
        .size(17.0)
        .font(fonts::BODY)
        .weight(Weight::SemiBold)
        .color(theme.text);

    let message = if lock.failed() {
        "Wrong password, try again"
    } else {
        ""
    };

    let message = Rectangle::new()
        .width(FIELD_WIDTH)
        .height(18.0)
        .align_child(Center, Center)
        .child(
            Text::new(message)
                .size(11.0)
                .font(fonts::BODY)
                .color(theme.status_err),
        );

    Column::new(children![name, field(lock, theme), message])
        .gap(10.0)
        .align(Center)
}

fn field(lock: &Lock, theme: &Theme) -> Rectangle {
    let placeholder = if lock.checking() {
        "Authenticating…"
    } else {
        "Password"
    };

    let input = TextInput::new(INPUT)
        .size(14.0)
        .color(theme.text)
        .placeholder(placeholder)
        .password()
        .focused()
        .on_change(|text| Typing::write().typing = !text.is_empty())
        .on_submit(submit);

    Rectangle::new()
        .width(FIELD_WIDTH)
        .height(FIELD_HEIGHT)
        .radius(16.0)
        .fill(theme.surface)
        .border(1.0, theme.primary)
        .padding(Padding {
            top: 0.0,
            right: 16.0,
            bottom: 0.0,
            left: 16.0,
        })
        .align_child(Start, Center)
        .child(input)
}

// the field empties either way: a wrong password is typed again from scratch
fn submit(password: String) {
    if password.is_empty() {
        return;
    }

    Lock::unlock(&password);
    thread::spawn(curtain::open_when_accepted);
    TextInput::set_text(INPUT, "");
}
