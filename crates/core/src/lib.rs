use std::fs;
use std::io;
use std::path::Path;

pub mod modules;
pub mod lsp;

#[derive(Debug, Default, Clone)]
pub struct Buffer {
    lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
    is_large: bool,
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
            is_large: false,
        }
    }

    pub fn from_text(text: &str) -> Self {
        let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        Self {
            lines,
            cursor_row: 0,
            cursor_col: 0,
            is_large: false,
        }
    }

    pub fn cursor(&self) -> (usize, usize) {
        (self.cursor_row, self.cursor_col)
    }

    pub fn from_file(path: impl AsRef<Path>) -> io::Result<Self> {
        let contents = fs::read_to_string(path)?;
        let mut buffer = Self::from_text(&contents);
        let byte_len = contents.len();
        buffer.is_large = byte_len > 1_000_000;
        Ok(buffer)
    }

    pub fn write_to_file(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.as_text())
    }

    pub fn line(&self, row: usize) -> Option<&str> {
        self.lines.get(row).map(|s| s.as_str())
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn is_large(&self) -> bool {
        self.is_large
    }

    pub fn set_cursor(&mut self, row: usize, col: usize) {
        let max_row = self.lines.len().saturating_sub(1);
        let row = row.min(max_row);
        let line_len = self.lines[row].chars().count();
        let col = col.min(line_len);
        self.cursor_row = row;
        self.cursor_col = col;
    }

    pub fn insert_char(&mut self, ch: char) {
        if ch == '\n' {
            self.split_line();
            return;
        }
        let line = self.lines.get_mut(self.cursor_row).expect("row in range");
        let idx = Self::char_to_byte_index(line, self.cursor_col);
        line.insert(idx, ch);
        self.cursor_col += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            let line = self.lines.get_mut(self.cursor_row).expect("row in range");
            let idx = Self::char_to_byte_index(line, self.cursor_col);
            let prev_idx = Self::char_to_byte_index(line, self.cursor_col - 1);
            line.replace_range(prev_idx..idx, "");
            self.cursor_col -= 1;
            return;
        }
        if self.cursor_row > 0 {
            let current = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            let line = self.lines.get_mut(self.cursor_row).expect("row in range");
            let prev_len = line.chars().count();
            line.push_str(&current);
            self.cursor_col = prev_len;
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
            return;
        }
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].chars().count();
        }
    }

    pub fn move_right(&mut self) {
        let line_len = self.lines[self.cursor_row].chars().count();
        if self.cursor_col < line_len {
            self.cursor_col += 1;
            return;
        }
        if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
            self.cursor_col = 0;
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor_row == 0 {
            return;
        }
        self.cursor_row -= 1;
        let line_len = self.lines[self.cursor_row].chars().count();
        self.cursor_col = self.cursor_col.min(line_len);
    }

    pub fn move_down(&mut self) {
        if self.cursor_row + 1 >= self.lines.len() {
            return;
        }
        self.cursor_row += 1;
        let line_len = self.lines[self.cursor_row].chars().count();
        self.cursor_col = self.cursor_col.min(line_len);
    }

    pub fn as_text(&self) -> String {
        self.lines.join("\n")
    }

    fn split_line(&mut self) {
        let line = self.lines.get_mut(self.cursor_row).expect("row in range");
        let idx = Self::char_to_byte_index(line, self.cursor_col);
        let right = line.split_off(idx);
        self.cursor_row += 1;
        self.cursor_col = 0;
        self.lines.insert(self.cursor_row, right);
    }

    fn char_to_byte_index(line: &str, col: usize) -> usize {
        if col == 0 {
            return 0;
        }
        line.char_indices()
            .nth(col)
            .map(|(idx, _)| idx)
            .unwrap_or_else(|| line.len())
    }
}

#[cfg(test)]
mod tests {
    use super::Buffer;

    #[test]
    fn insert_and_backspace() {
        let mut buf = Buffer::new();
        buf.insert_char('a');
        buf.insert_char('b');
        buf.insert_char('c');
        assert_eq!(buf.as_text(), "abc");
        assert_eq!(buf.cursor(), (0, 3));

        buf.backspace();
        assert_eq!(buf.as_text(), "ab");
        assert_eq!(buf.cursor(), (0, 2));
    }

    #[test]
    fn newline_splits_line() {
        let mut buf = Buffer::new();
        buf.insert_char('a');
        buf.insert_char('\n');
        buf.insert_char('b');
        assert_eq!(buf.as_text(), "a\nb");
        assert_eq!(buf.cursor(), (1, 1));
    }

    #[test]
    fn backspace_merges_lines() {
        let mut buf = Buffer::from_text("hi\nthere");
        buf.move_down();
        buf.backspace();
        assert_eq!(buf.as_text(), "hithere");
        assert_eq!(buf.cursor(), (0, 2));
    }

    #[test]
    fn movement_clamps_to_line_length() {
        let mut buf = Buffer::from_text("hello\nhi");
        buf.move_right();
        buf.move_right();
        buf.move_down();
        assert_eq!(buf.cursor(), (1, 2));
        buf.move_up();
        assert_eq!(buf.cursor(), (0, 2));
        buf.move_right();
        buf.move_right();
        buf.move_right();
        assert_eq!(buf.cursor(), (0, 5));
        buf.move_down();
        assert_eq!(buf.cursor(), (1, 2));
    }
}
