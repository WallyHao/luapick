//! Base16 palette tests.

use ratatui::style::Color;

use crate::ui::theme::Theme;

#[test]
fn embedded_palette_is_the_system_mulberry_scheme() {
    let theme = Theme::load().expect("embedded palette");
    assert_eq!(theme.0[0], Color::Rgb(0x12, 0x0b, 0x13));
    assert_eq!(theme.0[13], Color::Rgb(0x8c, 0x90, 0xc2));
}

#[test]
fn both_base16_formats_apply_custom_colours() {
    let scheme = include_str!("../../../config/theme/base16.yaml").replace("#8c90c2", "#112233");
    let flat = scheme
        .split_once("palette:\n")
        .expect("sample contains palette")
        .1
        .replace("  base", "base");
    for source in [&scheme, &flat] {
        let theme = Theme::parse(source).expect("valid palette");
        assert_eq!(theme.0[13], Color::Rgb(17, 34, 51));
    }
    assert!(
        Theme::parse(&flat.replace("base0D", "missing"))
            .expect_err("missing colour")
            .contains("base0D")
    );
}
