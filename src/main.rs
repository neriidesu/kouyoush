mod art;
mod bar;
mod clock;
mod media_extended;
mod overlay;
mod paths;
mod theme;
mod widgets;

use amane::App;

fn main() {
    App::new()
        .font("FiraCode Nerd Font")
        .window_per_monitor(bar::view)
        .window_per_monitor(overlay::view)
        .run();
}
