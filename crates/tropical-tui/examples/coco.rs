use ratatui::{
    layout::Rect,
    style::{Color, Stylize},
    widgets::{Block, Paragraph},
};
use tropical_tui::coco::{NAMES, art};

fn main() {
    let mut terminal = ratatui::init();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Block::new().bg(Color::Rgb(16, 22, 23)), area);
            for (i, name) in NAMES.iter().enumerate() {
                let x = area.width.saturating_sub(125) / 2 + 25 * i as u16;
                f.render_widget(
                    Paragraph::new(*name).white().bold().centered(),
                    Rect::new(x, 1, 23, 1),
                );
                f.render_widget(Paragraph::new(art(i, false)), Rect::new(x, 4, 24, 11));
                f.render_widget(Paragraph::new(art(i, true)), Rect::new(x + 7, 17, 12, 5));
            }
        })
        .unwrap();
    let _ = crossterm::event::read();
    ratatui::restore()
}
