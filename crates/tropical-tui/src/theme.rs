use ratatui::{
    style::{Color, Style},
    text::Span,
};
use std::sync::LazyLock;
pub const BG: Color = Color::Rgb(16, 22, 23);
pub const PANEL: Color = Color::Rgb(25, 34, 36);
pub const PAPER: Color = Color::Rgb(230, 239, 237);
pub const MUTED: Color = Color::Rgb(145, 166, 161);
pub const MINT: Color = Color::Rgb(98, 230, 188);
pub const GREEN: Color = Color::Rgb(85, 201, 139);
pub const MANGO: Color = Color::Rgb(255, 180, 84);
pub const CORAL: Color = Color::Rgb(255, 128, 117);
pub const BLUE: Color = Color::Rgb(116, 185, 255);
pub const BARK: Color = Color::Rgb(196, 122, 74);
pub const SAND: Color = Color::Rgb(255, 208, 116);
pub const INK: Color = Color::Rgb(10, 16, 18);
pub fn color(c: Color) -> Color {
    static THEME: LazyLock<String> = LazyLock::new(|| {
        if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
            || std::env::var("TERM").is_ok_and(|v| v == "dumb")
        {
            "mono".into()
        } else {
            std::env::var("TROPICAL_THEME").unwrap_or_default()
        }
    });
    match THEME.as_str() {
        "mono" => Color::Reset,
        "transparent" if c == BG => Color::Reset,
        "native" => match c {
            MINT => Color::Cyan,
            GREEN => Color::Green,
            MANGO | BARK | SAND => Color::Yellow,
            CORAL => Color::Red,
            BLUE => Color::Blue,
            INK => Color::Black,
            _ => Color::Reset,
        },
        _ => c,
    }
}
pub fn span(s: impl Into<String>, c: Color) -> Span<'static> {
    Span::styled(s.into(), Style::default().fg(color(c)))
}
