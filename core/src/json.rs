use std::collections::BTreeMap;

/// Minimal, zero-dependency JSON builder and flat-object parser for cross-platform portability.
pub fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn json_str_array(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| escape_json(s)).collect();
    format!("[{}]", inner.join(","))
}

/// Parses a flat JSON object (`{"key": "val", "num": 4, "flag": true}`) into a string map.
pub fn parse_flat_object(input: &str) -> Result<BTreeMap<String, String>, String> {
    let bytes = input.as_bytes();
    let mut idx = 0;
    let mut map = BTreeMap::new();

    skip_ws(bytes, &mut idx);
    if idx >= bytes.len() || bytes[idx] != b'{' {
        return Err("expected '{' at start of JSON object".to_string());
    }
    idx += 1;

    loop {
        skip_ws(bytes, &mut idx);
        if idx >= bytes.len() {
            return Err("unexpected end of JSON object".to_string());
        }
        if bytes[idx] == b'}' {
            break;
        }

        let key = parse_string(bytes, &mut idx)?;
        skip_ws(bytes, &mut idx);
        if idx >= bytes.len() || bytes[idx] != b':' {
            return Err(format!("expected ':' after key '{}'", key));
        }
        idx += 1;
        skip_ws(bytes, &mut idx);

        let value = parse_scalar(bytes, &mut idx)?;
        map.insert(key, value);

        skip_ws(bytes, &mut idx);
        if idx < bytes.len() && bytes[idx] == b',' {
            idx += 1;
            continue;
        }
        if idx < bytes.len() && bytes[idx] == b'}' {
            break;
        }
        return Err("expected ',' or '}' in JSON object".to_string());
    }

    Ok(map)
}

fn skip_ws(bytes: &[u8], idx: &mut usize) {
    while *idx < bytes.len() && matches!(bytes[*idx], b' ' | b'\t' | b'\n' | b'\r') {
        *idx += 1;
    }
}

fn parse_string(bytes: &[u8], idx: &mut usize) -> Result<String, String> {
    if *idx >= bytes.len() || bytes[*idx] != b'"' {
        return Err("expected '\"'".to_string());
    }
    *idx += 1;
    let mut out = String::new();
    while *idx < bytes.len() {
        let b = bytes[*idx];
        *idx += 1;
        match b {
            b'"' => return Ok(out),
            b'\\' => {
                if *idx >= bytes.len() {
                    return Err("unterminated escape sequence".to_string());
                }
                let esc = bytes[*idx];
                *idx += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    _ => out.push(esc as char),
                }
            }
            _ => {
                // Collect UTF-8 slice safely
                let start = *idx - 1;
                while *idx < bytes.len() && bytes[*idx] != b'"' && bytes[*idx] != b'\\' {
                    *idx += 1;
                }
                let s = std::str::from_utf8(&bytes[start..*idx])
                    .map_err(|e| format!("invalid UTF-8: {}", e))?;
                out.push_str(s);
            }
        }
    }
    Err("unterminated JSON string".to_string())
}

fn parse_scalar(bytes: &[u8], idx: &mut usize) -> Result<String, String> {
    if *idx >= bytes.len() {
        return Err("unexpected end of JSON value".to_string());
    }
    if bytes[*idx] == b'"' {
        return parse_string(bytes, idx);
    }
    let start = *idx;
    while *idx < bytes.len()
        && !matches!(bytes[*idx], b',' | b'}' | b' ' | b'\t' | b'\n' | b'\r')
    {
        *idx += 1;
    }
    let raw = std::str::from_utf8(&bytes[start..*idx])
        .map_err(|e| format!("invalid UTF-8 scalar: {}", e))?;
    Ok(raw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_flat_object() {
        let input = r#"{"name": "debian-arm64", "memory_mb": 4096, "uefi": true}"#;
        let parsed = parse_flat_object(input).unwrap();
        assert_eq!(parsed.get("name").unwrap(), "debian-arm64");
        assert_eq!(parsed.get("memory_mb").unwrap(), "4096");
        assert_eq!(parsed.get("uefi").unwrap(), "true");
    }
}
