//! Narrow-terminal layout tests.

use super::*;

#[test]
fn forty_by_twelve_keeps_card_capsules_and_preview() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 40, 12);
    let buffer = terminal.backend().buffer();

    assert_cell(&terminal, 1, 1, "╭");
    assert_cell(&terminal, 38, 1, "╮");
    assert_cell(&terminal, 1, 10, "╰");
    let prompt_line = text(&terminal, 2);
    assert!(
        prompt_line.contains("NAV") && prompt_line.contains("1 / 5"),
        "mode and count survive 40x12"
    );
    assert!(
        (2..38).all(|x| buffer[(x, 3)].symbol() == " "),
        "the gap survives 40x12"
    );
    let footer = text(&terminal, 9);
    assert!(
        footer.contains("files.lua"),
        "narrow footer keeps the script name: {footer:?}"
    );
    assert!(
        screen(&terminal).contains("Access"),
        "narrow preview keeps text"
    );
}

#[test]
fn twenty_four_by_eight_is_full_bleed_and_hides_preview() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Below, None);
    let terminal = render(&mut app, theme, 24, 8);
    let buffer = terminal.backend().buffer();

    assert_cell(&terminal, 0, 0, "╭");
    assert_cell(&terminal, 23, 0, "╮");
    assert_cell(&terminal, 0, 7, "╰");
    assert_cell(&terminal, 23, 7, "╯");
    assert!(
        text(&terminal, 1).contains("NAV"),
        "mode label survives 24x8"
    );
    assert!(
        (1..23).all(|x| buffer[(x, 2)].symbol() == " "),
        "the gap survives 24x8"
    );
    let row = text(&terminal, 3);
    assert!(
        row.contains("workspace") && row.contains('\u{e0b6}'),
        "one result row survives 24x8 as a capsule"
    );
    assert_fill(&terminal, 11, 3, theme.0[13]);
    assert!(
        text(&terminal, 6).contains("files.lua"),
        "footer script survives 24x8"
    );
    assert!(
        !screen(&terminal).contains("Access"),
        "the preview yields to the list at 24x8"
    );
}

#[test]
fn sixteen_by_six_clips_the_focus_capsule() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Right, None);
    let terminal = render(&mut app, theme, 16, 6);

    let row = text(&terminal, 3);
    assert!(
        row.contains("wo") && row.contains('…') && row.contains('\u{e0b4}'),
        "a clipped label ellipsizes and still closes the focus capsule: {row}"
    );
}
