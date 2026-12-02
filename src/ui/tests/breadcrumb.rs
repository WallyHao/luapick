//! Breadcrumb hierarchy tests.

use super::*;
use crate::ui::breadcrumb;

#[test]
fn path_segments_use_a_colour_gradient() {
    let theme = Theme::load().expect("bundled palette");
    let line = breadcrumb::line("/home/alice/src", 100, theme);

    assert_eq!(line.spans.len(), 5);
    assert_eq!(line.spans[0].style.fg, Some(theme.0[4]));
    assert_eq!(line.spans[2].style.fg, Some(theme.0[5]));
    assert_eq!(line.spans[4].style.fg, Some(theme.0[13]));
    assert!(
        line.spans[4]
            .style
            .add_modifier
            .contains(ratatui::style::Modifier::BOLD)
    );
}
