//! Plain-text sanitization for untrusted upstream content and CLI display.

/// Remove ANSI escape sequences and C0/C1 control characters while preserving
/// newlines and tabs.
///
/// Upstream HTML, prose and code snippets are untrusted display data. Stripping
/// control characters prevents terminal title spoofing, color injection and
/// other escape-sequence abuse in CLI output and generated Markdown without
/// altering ordinary Strudel syntax.
pub fn sanitize_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for next in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    for next in chars.by_ref() {
                        if next == '\x07' {
                            break;
                        }
                        if next == '\x1b' {
                            if chars.peek() == Some(&'\\') {
                                chars.next();
                            }
                            break;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        if ch == '\n' || ch == '\t' || !ch.is_control() {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_ansi_and_control_characters_but_keeps_code() {
        let raw = "\x1b]0;spoofed title\x07\x1b[31msound(\"bd sd\")\x1b[0m\x00\r\nline\t2\u{9b}";
        assert_eq!(sanitize_text(raw), "sound(\"bd sd\")\nline\t2");
    }
}
