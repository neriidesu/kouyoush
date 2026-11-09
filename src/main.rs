mod bar;
mod clock;
mod theme;

use amane::App;

fn main() {
    App::new()
        .font("FiraCode Nerd Font")
        .window_per_monitor(bar::view)
        .run();
}
