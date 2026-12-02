//! Editor and search prompt tests.

use super::*;
use crate::app::model::Op;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Position;

#[test]
fn editing_draws_capsule_label_mask_and_cursor() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Single, Some(2));
    let mut terminal = render(&mut app, theme, 100, 30);

    let prompt_line = text(&terminal, 2);
    assert!(
        prompt_line.contains("EDIT") && !prompt_line.contains('❯'),
        "mode label switches to EDIT"
    );
    assert_has(&terminal, 2, "token");
    assert!(
        prompt_line.contains("•••••••"),
        "secret field editor stays masked"
    );
    assert!(
        text(&terminal, 27).contains("marked"),
        "footer keeps its marks capsule"
    );
    assert_eq!(
        terminal
            .get_cursor_position()
            .expect("drawing places a cursor"),
        Position::new(22, 2),
        "caret sits after the masked draft inside the capsule line"
    );
}

#[test]
fn search_places_cursor_after_query() {
    let theme = Theme::load().expect("bundled palette");
    let mut app = sample(Preview::Single, None);
    app.view.keys.insert("/".into(), Op::Search);
    assert!(
        app.key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE))
            .is_none(),
        "search binding opens the editor"
    );
    for c in ['l', 'a'] {
        assert!(
            app.key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
                .is_none(),
            "typing stays in the editor"
        );
    }
    let mut terminal = render(&mut app, theme, 100, 30);

    let prompt_line = text(&terminal, 2);
    assert!(
        prompt_line.contains("FIND") && !prompt_line.contains('❯'),
        "mode label switches to FIND"
    );
    assert_has(&terminal, 2, "la");
    assert_eq!(
        terminal
            .get_cursor_position()
            .expect("drawing places a cursor"),
        Position::new(11, 2),
        "caret sits immediately after the query"
    );
}
