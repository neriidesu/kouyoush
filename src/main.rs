mod art;
mod bar;
mod clock;
mod media_extended;
mod paths;
mod theme;

use amane::App;

fn main() {
    App::new()
        .font("FiraCode Nerd Font")
        .window_per_monitor(bar::view)
        .run();
}
