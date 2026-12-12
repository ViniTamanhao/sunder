//! Stop formatting at the output ceiling, even with repeated guest frame names.
use std::fmt::{self, Write};

struct Buffer(String);
const LIMIT: usize = 8192;
impl Write for Buffer {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let room = LIMIT.saturating_sub(self.0.len());
        if text.len() > room {
            self.0.push_str(&text[..text.floor_char_boundary(room)]);
            return Err(fmt::Error);
        }
        self.0.push_str(text);
        Ok(())
    }
}
pub fn bounded(args: fmt::Arguments<'_>) -> String {
    let mut out = Buffer(String::new());
    // The only sink error is intentional truncation.
    let _ = out.write_fmt(args);
    out.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_without_splitting_utf8() {
        let text = "x".repeat(LIMIT - 1);
        assert_eq!(bounded(format_args!("{text}é more")), text);
    }
}
