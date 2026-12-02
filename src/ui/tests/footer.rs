//! Footer capsules and preview assertions.

use super::*;

#[test]
fn marked_footer_shows_status_script_and_marks() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);

    let footer_line = text(&terminal, 27);
    assert_has(&terminal, 2, "connection profile");
    assert_has(&terminal, 27, "files.lua");
    assert!(!footer_line.contains("connection profile"));
    assert_caps(&terminal, 27, 0, 0);
    let script_x =
        u16::try_from(footer_line.find("files.lua").expect("script label")).expect("script column");
    assert_ink(&terminal, script_x, 27, theme.0[4]);
    assert!(footer_line.contains("● 1 marked"), "marks are summarised");
    assert!(
        !footer_line.contains("find") && !footer_line.contains("Enter"),
        "no operation tutorial is drawn"
    );
}

#[test]
fn unmarked_footer_shows_script_name_instead_of_rows() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Single, None);
    app.marks.clear();
    let terminal = render(&mut app, theme, 100, 30);

    assert_caps(&terminal, 27, 0, 0);
    assert_has(&terminal, 27, "files.lua");
    assert!(!text(&terminal, 27).contains("connection profile"));
    assert!(!text(&terminal, 27).contains("rows"));
}

#[test]
fn preview_is_drawn_beside_the_list() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);

    let body = text(&terminal, 4);
    assert!(
        body.matches('│').count() >= 3,
        "card edges and the preview rule all draw"
    );
    assert!(
        screen(&terminal).contains("Access"),
        "text panel content is rendered inside the card"
    );
}
#[test]
fn wide_preview_clips_and_pans_horizontally() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    app.view.panel = Some(StyledText::plain(
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
    ));
    let terminal = render(&mut app, theme, 100, 30);
    assert!(
        !screen(&terminal).contains("STUVWXYZ"),
        "long preview lines are clipped instead of wrapped"
    );

    app.hscroll = 18;
    let terminal = render(&mut app, theme, 100, 30);
    assert!(
        screen(&terminal).contains("STUVWXYZ"),
        "the preview pans to the right when hscroll is set"
    );
}
