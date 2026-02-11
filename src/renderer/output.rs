use super::buffer::FrameBuffer;
use crossterm::{
    cursor, queue,
    style::{self, Color, Print, SetBackgroundColor, SetForegroundColor},
};
use std::io::{self, Write};

pub fn flush_diff(buffer: &mut FrameBuffer, stdout: &mut impl Write) -> io::Result<()> {
    let changes = buffer.diff();
    if changes.is_empty() {
        return Ok(());
    }

    let mut last_fg = Color::Reset;
    let mut last_bg = Color::Reset;
    let mut last_x: Option<usize> = None;
    let mut last_y: Option<usize> = None;

    for (x, y, cell) in changes {
        // Only move cursor if not sequential
        let need_move = !matches!((last_x, last_y), (Some(lx), Some(ly)) if ly == y && lx + 1 == x);

        if need_move {
            queue!(stdout, cursor::MoveTo(x as u16, y as u16))?;
        }

        if cell.fg != last_fg {
            queue!(stdout, SetForegroundColor(cell.fg))?;
            last_fg = cell.fg;
        }
        if cell.bg != last_bg {
            queue!(stdout, SetBackgroundColor(cell.bg))?;
            last_bg = cell.bg;
        }

        queue!(stdout, Print(cell.ch))?;
        last_x = Some(x);
        last_y = Some(y);
    }

    // Reset colors
    queue!(stdout, style::ResetColor)?;

    Ok(())
}
