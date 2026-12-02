//! Wide-card layout, prompt and row rendering.

use super::*;
use ratatui::layout::Rect;

#[test]
fn viewport_reports_terminal_and_preview_content() {
    assert_eq!(
        viewport(Rect::new(0, 0, 100, 30), Preview::Right),
        Viewport {
            width: 100,
            height: 30,
            preview_width: 44,
            preview_height: 23,
        }
    );
    let single = viewport(Rect::new(0, 0, 100, 30), Preview::Single);
    assert_eq!((single.preview_width, single.preview_height), (0, 0));
}

#[test]
fn wide_card_inset_and_spacer() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);
    let buffer = terminal.backend().buffer();

    assert_cell(&terminal, 1, 1, "╭");
    assert_cell(&terminal, 98, 1, "╮");
    assert_cell(&terminal, 1, 28, "╰");
    assert!(
        (2..98).all(|x| buffer[(x, 3)].symbol() == " "),
        "one blank row separates the prompt from the rows"
    );
}

#[test]
fn prompt_has_mode_label_and_position() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);

    let prompt_line = text(&terminal, 2);
    assert!(
        prompt_line.contains("NAV") && !prompt_line.contains('❯'),
        "mode label carries the mode without an arrow"
    );
    assert!(
        !prompt_line.contains(CAP_LEFT) && !prompt_line.contains(CAP_RIGHT),
        "the mode is no longer a capsule"
    );
    assert_has(&terminal, 2, "1 / 5");
    assert_ink(&terminal, 3, 2, theme.0[7]);
}

#[test]
fn focused_row_uses_two_capsules() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);

    let first = text(&terminal, 4);
    assert_caps(&terminal, 4, 1, 2);
    assert!(
        first.contains("01") && first.contains("workspace") && first.contains("staging"),
        "sequence number, focused label and value share the row"
    );
    assert_fill(&terminal, 4, 4, theme.0[7]);
    assert_ink(&terminal, 8, 4, theme.0[7]);
    assert_fill(&terminal, 9, 4, theme.0[13]);
    assert_fill(&terminal, 33, 4, theme.0[13]);
}

#[test]
fn underlined_rows_render_underlined_labels() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    app.view.rows[0].label.rich.lines[0].spans[0]
        .style
        .add_modifier
        .insert(Modifier::UNDERLINED);
    let terminal = render(&mut app, theme, 100, 30);
    let line = text(&terminal, 4);
    let column = line.find("workspace").expect("label is drawn");
    let cell = &terminal.backend().buffer()[(u16::try_from(column).expect("label column fits"), 4)];
    assert!(
        cell.modifier.contains(Modifier::UNDERLINED),
        "underlined row label has the underline modifier: {cell:?}"
    );
}

#[test]
fn plain_rows_keep_marks_and_mask_secrets() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);

    let second = text(&terminal, 5);
    assert!(
        second.contains("02") && second.contains('●') && second.contains("region"),
        "plain rows keep a sequence number and the mark dot"
    );
    assert!(
        text(&terminal, 6).contains("•••••••"),
        "secret field is masked"
    );
    assert!(!screen(&terminal).contains("hunter2"), "secret never leaks");
}

#[test]
fn notes_are_inert() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 100, 30);

    let note = text(&terminal, 8);
    assert!(
        note.contains("Credentials") && !note.contains('❯') && !note.contains('●'),
        "inert note has no marker"
    );
}
