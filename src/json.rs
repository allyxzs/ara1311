//! Minimal JSON helpers (no external crates): parse the route request, escape strings.
use crate::nucleo::{Request, Room};

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Value text after `"key":` inside `obj`, if present.
fn after_key<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    obj[i..].trim_start().strip_prefix(':').map(|r| r.trim_start())
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let rest = after_key(obj, key)?.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next()? {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let rest = after_key(obj, key)?;
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let rest = after_key(obj, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Parse {"budgetMinutes":120,"interest":"art","stepFreeOnly":true,"rooms":[{...}]}.
/// Top-level keys may appear in any order; room objects never reuse these
/// key names, so searching the whole input for them is safe.
pub fn parse_request(input: &str) -> Result<Request, String> {
    let budget_minutes =
        field_num(input, "budgetMinutes").ok_or("missing budgetMinutes")?;
    let interest = field_str(input, "interest").unwrap_or_default();
    let step_free_only = field_bool(input, "stepFreeOnly").unwrap_or(false);

    // Room objects are the {...} blocks nested inside the outer object.
    let mut rooms = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in input.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            rooms.push(Room {
                                name,
                                theme: field_str(obj, "theme").unwrap_or_default(),
                                minutes: field_num(obj, "minutes")
                                    .ok_or("missing minutes")?,
                                appeal: field_num(obj, "appeal")
                                    .ok_or("missing appeal")?,
                                step_free: field_bool(obj, "stepFree").unwrap_or(false),
                                highlight: field_str(obj, "highlight").unwrap_or_default(),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if rooms.is_empty() {
        return Err("no rooms found".into());
    }
    Ok(Request { budget_minutes, interest, step_free_only, rooms })
}
