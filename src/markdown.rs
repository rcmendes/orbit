//! Readable terminal rendering of the Markdown in Issue bodies and comments.
//!
//! Display only: storage and `--json` always keep the raw Markdown. Styling
//! uses ANSI when `color` is set (a TTY without `NO_COLOR`); otherwise the
//! markers are dropped or turned into plain-text equivalents.
//! shortcut: covers the common subset (no nested emphasis across spans, no
//! HTML, no reference links), swap for a Markdown crate if that is not enough.

use std::io::IsTerminal;

/// Whether stdout can show ANSI styling.
pub fn color_enabled() -> bool {
    std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}

/// Renders `text` for display, styling with ANSI only when `color` is set.
pub fn render(text: &str, color: bool) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut in_fence = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        } else if in_fence {
            out.push(format!("    {line}"));
        } else if is_table_row(line) && lines.get(i + 1).is_some_and(|l| is_separator(l)) {
            let end = (i..lines.len())
                .find(|&j| !is_table_row(lines[j]))
                .unwrap_or(lines.len());
            out.extend(render_table(&lines[i..end]));
            i = end;
            continue;
        } else {
            out.push(render_line(line, color));
        }
        i += 1;
    }
    out.join("\n")
}

fn render_line(line: &str, color: bool) -> String {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && trimmed[hashes..].starts_with(' ') {
        let title = trimmed[hashes..].trim();
        return match hashes {
            1 | 2 => {
                let rule = if hashes == 1 { '=' } else { '-' };
                let width = inline(title, false).chars().count();
                format!(
                    "{}\n{}",
                    inline(title, color),
                    rule.to_string().repeat(width)
                )
            }
            _ => style(&inline(title, color), "1", "22", color),
        };
    }
    if let Some(quote) = trimmed.strip_prefix('>') {
        return format!("{indent}│ {}", inline(quote.trim_start(), color));
    }
    if let Some((marker, rest)) = list_item(trimmed) {
        return format!("{indent}{marker} {}", inline(rest, color));
    }
    inline(line, color)
}

/// Splits a list line into its display marker and text.
fn list_item(line: &str) -> Option<(String, &str)> {
    let rest = ["- ", "* ", "+ "]
        .iter()
        .find_map(|bullet| line.strip_prefix(bullet));
    if let Some(rest) = rest {
        for (task, mark) in [("[ ] ", "☐"), ("[x] ", "☑"), ("[X] ", "☑")] {
            if let Some(text) = rest.strip_prefix(task) {
                return Some((mark.to_string(), text));
            }
        }
        return Some(("•".to_string(), rest));
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        return Some((line[..=digits].to_string(), &line[digits + 2..]));
    }
    None
}

fn is_table_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

fn is_separator(line: &str) -> bool {
    is_table_row(line)
        && line.chars().any(|c| c == '-')
        && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn cells(row: &str) -> Vec<String> {
    let row = row.trim();
    let row = row.strip_prefix('|').unwrap_or(row);
    let row = row.strip_suffix('|').unwrap_or(row);
    row.split('|')
        .map(|cell| inline(cell.trim(), false))
        .collect()
}

fn render_table(rows: &[&str]) -> Vec<String> {
    let parsed: Vec<Vec<String>> = rows
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != 1)
        .map(|(_, row)| cells(row))
        .collect();
    let columns = parsed.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|c| {
            parsed
                .iter()
                .map(|row| row.get(c).map_or(0, |cell| cell.chars().count()))
                .max()
                .unwrap_or(0)
        })
        .collect();
    let format_row = |row: &Vec<String>| {
        let padded: Vec<String> = (0..columns)
            .map(|c| {
                let cell = row.get(c).map_or("", String::as_str);
                format!("{cell}{}", " ".repeat(widths[c] - cell.chars().count()))
            })
            .collect();
        padded.join(" │ ").trim_end().to_string()
    };
    let rule: Vec<String> = widths.iter().map(|w| "─".repeat(*w)).collect();
    let mut out = vec![format_row(&parsed[0]), rule.join("─┼─")];
    out.extend(parsed[1..].iter().map(format_row));
    out
}

fn style(text: &str, on: &str, off: &str, color: bool) -> String {
    if color {
        format!("\x1b[{on}m{text}\x1b[{off}m")
    } else {
        text.to_string()
    }
}

/// Renders the inline spans: code, bold, italic and links.
fn inline(text: &str, color: bool) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let span = if c == '`' {
            delimited(rest, "`").map(|(inner, tail)| {
                let shown = if color {
                    style(inner, "36", "39", true)
                } else {
                    format!("`{inner}`")
                };
                (shown, tail)
            })
        } else if rest.starts_with("**") || rest.starts_with("__") {
            delimited(rest, &rest[..2])
                .map(|(inner, tail)| (style(&inline(inner, color), "1", "22", color), tail))
        } else if c == '*' && !rest[1..].starts_with(' ') {
            delimited(rest, "*")
                .map(|(inner, tail)| (style(&inline(inner, color), "3", "23", color), tail))
        } else if c == '[' {
            link(rest, color)
        } else {
            None
        };
        match span {
            Some((shown, tail)) => {
                out.push_str(&shown);
                rest = tail;
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    out
}

/// `text` starts with `delim`; returns the non-empty span up to its closing
/// `delim`, and what follows.
fn delimited<'a>(text: &'a str, delim: &str) -> Option<(&'a str, &'a str)> {
    let body = &text[delim.len()..];
    let end = body.find(delim).filter(|&end| end > 0)?;
    Some((&body[..end], &body[end + delim.len()..]))
}

fn link(text: &str, color: bool) -> Option<(String, &str)> {
    let (label, tail) = delimited_pair(text)?;
    let (url, tail) = tail.strip_prefix('(')?.split_once(')')?;
    Some((format!("{} ({url})", inline(label, color)), tail))
}

fn delimited_pair(text: &str) -> Option<(&str, &str)> {
    let (label, tail) = text[1..].split_once(']')?;
    Some((label, tail))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Title\n\nSome **bold**, *italic* and `code` with [a link](https://x.io).\n\n## Steps\n\n- one\n  - nested\n1. first\n- [ ] todo\n- [x] done\n\n| Name | Role |\n|------|------|\n| Ana | Admin |\n| Bo | User |\n\n```\n# not a heading\n```";

    #[test]
    fn renders_plain_text_without_ansi() {
        let out = render(SAMPLE, false);
        assert!(!out.contains('\x1b'));
        assert!(out.starts_with("Title\n=====\n"));
        assert!(out.contains("Some bold, italic and `code` with a link (https://x.io)."));
        assert!(out.contains("Steps\n-----"));
        assert!(out.contains("• one\n  • nested\n1. first\n☐ todo"));
        assert!(out.contains("☑ done"));
        assert!(out.contains("Name │ Role\n─────┼──────\nAna  │ Admin\nBo   │ User"));
        assert!(out.contains("    # not a heading"));
    }

    #[test]
    fn styles_with_ansi_when_color_is_on() {
        let out = render("**b** *i* `c`", true);
        assert_eq!(out, "\x1b[1mb\x1b[22m \x1b[3mi\x1b[23m \x1b[36mc\x1b[39m");
    }

    #[test]
    fn leaves_unmatched_markers_alone() {
        assert_eq!(
            render("2 * 3 = 6, snake_case, a**b", false),
            "2 * 3 = 6, snake_case, a**b"
        );
    }
}
