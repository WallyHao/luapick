//! Smoke coverage for every layout at a tiny terminal size.

use super::*;

#[test]
fn every_layout_renders_at_tiny_sizes() {
    let theme = Theme::load().expect("bundled palette");
    for layout in [
        Preview::Single,
        Preview::Right,
        Preview::Left,
        Preview::Above,
        Preview::Below,
    ] {
        for edit in [None, Some(2)] {
            let mut app = sample(layout, edit);
            let _terminal = render(&mut app, theme, 10, 5);
        }
    }
}
