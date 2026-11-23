use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use amane::Animation;

use crate::motion::FAST_EFFECTS;

thread_local! {
    /*
     * glides the view reads by name; kept outside the services because the
     * view sets their targets, and a service write from the view would draw
     * frames forever
     */
    static ANIMS: RefCell<HashMap<String, Animation>> = RefCell::new(HashMap::new());
}

// slides toward whatever the view wants this frame, starting where it was first asked for
pub fn follow(name: &str, target: f32, milliseconds: u64) -> f32 {
    animate(name, target, |value| {
        Animation::new(value).duration(Duration::from_millis(milliseconds))
    })
}

// the same, but a new one starts from 0, so its first target is played in
pub fn appear(name: &str, target: f32, milliseconds: u64) -> f32 {
    animate(name, target, |_| {
        Animation::new(0.0).duration(Duration::from_millis(milliseconds))
    })
}

// the same for a color change, 0 for the first color and 1 for the second
pub fn fade(name: &str, target: f32) -> f32 {
    animate(name, target, |value| {
        Animation::new(value).duration(Duration::from_millis(FAST_EFFECTS))
    })
}

fn animate(name: &str, target: f32, start: impl FnOnce(f32) -> Animation) -> f32 {
    ANIMS.with_borrow_mut(|anims| {
        if !anims.contains_key(name) {
            anims.insert(String::from(name), start(target));
        }

        let anim = anims
            .get_mut(name)
            .expect("failed to find the glide just added");

        anim.to(target);

        anim.value()
    })
}
