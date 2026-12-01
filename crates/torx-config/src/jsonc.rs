//! JSONC parsing (comments, trailing commas) and serialization. Object
//! key order is preserved, so serialized configs stay diff-friendly.

use std::fmt;

use crate::error::Span;

/// A JSONC value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> Option<u32> {
        self.as_f64().filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= u32::MAX as f64).map(|n| n as u32)
    }

    pub fn as_i32(&self) -> Option<i32> {
        self.as_f64().filter(|n| n.fract() == 0.0 && *n >= i32::MIN as f64 && *n <= i32::MAX as f64).map(|n| n as i32)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Value::Object(v) => Some(v),
            _ => None,
        }
    }

    /// Pretty serializer (2-space indent).
    pub fn to_jsonc_pretty(&self) -> String {
        let mut out = String::new();
        write_value(self, &mut out, 0, true);
        out
    }

    /// Compact serializer.
    pub fn to_jsonc(&self) -> String {
        let mut out = String::new();
        write_value(self, &mut out, 0, false);
        out
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_jsonc())
    }
}

fn indent(out: &mut String, depth: usize, pretty: bool) {
    if pretty {
        for _ in 0..depth {
            out.push_str("  ");
        }
    }
}

fn write_value(v: &Value, out: &mut String, depth: usize, pretty: bool) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Num(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                out.push_str(&format!("{}", *n as i64));
            } else {
                out.push_str(&format!("{n}"));
            }
        }
        Value::Str(s) => write_string(s, out),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                }
                indent(out, depth + 1, pretty);
                write_value(item, out, depth + 1, pretty);
            }
            if pretty {
                out.push('\n');
                indent(out, depth, pretty);
            }
            out.push(']');
        }
        Value::Object(pairs) => {
            if pairs.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, (k, val)) in pairs.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                }
                indent(out, depth + 1, pretty);
                write_string(k, out);
                out.push(':');
                if pretty {
                    out.push(' ');
                }
                write_value(val, out, depth + 1, pretty);
            }
            if pretty {
                out.push('\n');
                indent(out, depth, pretty);
            }
            out.push('}');
        }
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

/// Parse a JSONC document. Errors carry 1-based line/column.
pub fn parse(src: &str) -> Result<Value, crate::error::ConfigError> {
    let file = "<jsonc>";
    let mut p = Parser { src: src.as_bytes(), pos: 0 };
    p.skip_ws();
    let v = p.value(file)?;
    p.skip_ws();
    if p.pos < p.src.len() {
        return Err(p.err(file, "trailing content after JSON document"));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn err(&self, file: &str, msg: &str) -> crate::error::ConfigError {
        crate::error::ConfigError::new(file, self.span(), msg)
    }

    fn span(&self) -> Span {
        let mut line = 1;
        let mut col = 1;
        for &b in &self.src[..self.pos.min(self.src.len())] {
            if b == b'\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        Span { line, col }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        loop {
            match self.peek() {
                Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') => self.pos += 1,
                Some(b'/') if self.src.get(self.pos + 1) == Some(&b'/') => {
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        if c == b'\n' {
                            break;
                        }
                    }
                }
                Some(b'/') if self.src.get(self.pos + 1) == Some(&b'*') => {
                    self.pos += 2;
                    while self.pos < self.src.len() {
                        if self.src[self.pos] == b'*' && self.src.get(self.pos + 1) == Some(&b'/') {
                            self.pos += 2;
                            break;
                        }
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn value(&mut self, file: &str) -> Result<Value, crate::error::ConfigError> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.object(file),
            Some(b'[') => self.array(file),
            Some(b'"') => Ok(Value::Str(self.string(file)?)),
            Some(b't') => self.keyword(file, "true", Value::Bool(true)),
            Some(b'f') => self.keyword(file, "false", Value::Bool(false)),
            Some(b'n') => self.keyword(file, "null", Value::Null),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.number(file),
            Some(_) => Err(self.err(file, "unexpected character")),
            None => Err(self.err(file, "unexpected end of input")),
        }
    }

    fn keyword(&mut self, file: &str, kw: &str, v: Value) -> Result<Value, crate::error::ConfigError> {
        if self.src[self.pos..].starts_with(kw.as_bytes()) {
            self.pos += kw.len();
            Ok(v)
        } else {
            Err(self.err(file, "invalid keyword"))
        }
    }

    fn object(&mut self, file: &str) -> Result<Value, crate::error::ConfigError> {
        self.pos += 1; // {
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Object(pairs));
        }
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                // trailing comma
                self.pos += 1;
                return Ok(Value::Object(pairs));
            }
            let key = self.string(file)?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.err(file, "expected ':' after object key"));
            }
            self.pos += 1;
            let val = self.value(file)?;
            pairs.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(pairs));
                }
                _ => return Err(self.err(file, "expected ',' or '}' in object")),
            }
        }
    }

    fn array(&mut self, file: &str) -> Result<Value, crate::error::ConfigError> {
        self.pos += 1; // [
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                // trailing comma
                self.pos += 1;
                return Ok(Value::Array(items));
            }
            let v = self.value(file)?;
            items.push(v);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.err(file, "expected ',' or ']' in array")),
            }
        }
    }

    fn string(&mut self, file: &str) -> Result<String, crate::error::ConfigError> {
        if self.peek() != Some(b'"') {
            return Err(self.err(file, "expected string"));
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err(self.err(file, "unterminated string")),
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.peek() {
                        Some(b'"') => out.push('"'),
                        Some(b'\\') => out.push('\\'),
                        Some(b'/') => out.push('/'),
                        Some(b'b') => out.push('\u{0008}'),
                        Some(b'f') => out.push('\u{000C}'),
                        Some(b'n') => out.push('\n'),
                        Some(b'r') => out.push('\r'),
                        Some(b't') => out.push('\t'),
                        Some(b'u') => {
                            self.pos += 1;
                            let cp = self.hex4(file)?;
                            // Surrogate pair handling
                            if (0xD800..0xDC00).contains(&cp) {
                                if self.src[self.pos..].starts_with(b"\\u") {
                                    self.pos += 2;
                                    let lo = self.hex4(file)?;
                                    let combined = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    out.push(char::from_u32(combined).ok_or_else(|| self.err(file, "invalid surrogate pair"))?);
                                } else {
                                    return Err(self.err(file, "lone high surrogate"));
                                }
                            } else {
                                out.push(char::from_u32(cp).ok_or_else(|| self.err(file, "invalid unicode escape"))?);
                            }
                            continue;
                        }
                        _ => return Err(self.err(file, "invalid escape")),
                    }
                    self.pos += 1;
                }
                Some(_) => {
                    // Consume one UTF-8 character.
                    let rest = std::str::from_utf8(&self.src[self.pos..])
                        .map_err(|_| self.err(file, "invalid UTF-8"))?;
                    let c = rest.chars().next().unwrap();
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }

    fn hex4(&mut self, file: &str) -> Result<u32, crate::error::ConfigError> {
        if self.pos + 4 > self.src.len() {
            return Err(self.err(file, "truncated unicode escape"));
        }
        let s = std::str::from_utf8(&self.src[self.pos..self.pos + 4])
            .map_err(|_| self.err(file, "invalid unicode escape"))?;
        let v = u32::from_str_radix(s, 16).map_err(|_| self.err(file, "invalid unicode escape"))?;
        self.pos += 4;
        Ok(v)
    }

    fn number(&mut self, file: &str) -> Result<Value, crate::error::ConfigError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.src[start..self.pos]).unwrap();
        text.parse::<f64>()
            .map(Value::Num)
            .map_err(|_| self.err(file, "invalid number"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_json() {
        let v = parse(r#"{"a": 1, "b": [true, null, "x"], "c": {"d": -2.5}}"#).unwrap();
        assert_eq!(v.get("a").unwrap().as_u32(), Some(1));
        assert_eq!(v.get("b").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(v.get("c").unwrap().get("d").unwrap().as_f64(), Some(-2.5));
    }

    #[test]
    fn parses_comments_and_trailing_commas() {
        let src = r#"
        {
            // line comment
            "mode": "dock", /* block
            comment */
            "pinned": ["firefox", "foot",],
            "gaps": 8,
        }
        "#;
        let v = parse(src).unwrap();
        assert_eq!(v.get("mode").unwrap().as_str(), Some("dock"));
        assert_eq!(v.get("pinned").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(v.get("gaps").unwrap().as_u32(), Some(8));
    }

    #[test]
    fn parses_escapes() {
        let v = parse(r#""a\nb\tc\"d\\eAé""#).unwrap();
        assert_eq!(v.as_str().unwrap(), "a\nb\tc\"d\\eAé");
    }

    #[test]
    fn parses_surrogate_pairs() {
        let v = parse(r#""😀""#).unwrap();
        assert_eq!(v.as_str().unwrap(), "😀");
    }

    #[test]
    fn error_has_position() {
        let err = parse("{\n  \"a\": tru\n}").unwrap_err();
        assert_eq!(err.at.line, 2);
        assert!(err.message.contains("keyword"));
    }

    #[test]
    fn trailing_content_is_error() {
        assert!(parse("{} {}").is_err());
        assert!(parse("{}").is_ok());
    }

    #[test]
    fn round_trip_pretty() {
        let src = r#"{"a":1,"b":["x","y"],"c":{"d":true}}"#;
        let v = parse(src).unwrap();
        let pretty = v.to_jsonc_pretty();
        let v2 = parse(&pretty).unwrap();
        assert_eq!(v, v2);
    }

    #[test]
    fn compact_writer_preserves_key_order() {
        let v = parse(r#"{"z":1,"a":2,"m":3}"#).unwrap();
        let s = v.to_jsonc();
        assert!(s.starts_with("{\"z\":1,\"a\":2,\"m\":3}"), "got {s}");
    }

    #[test]
    fn empty_containers() {
        let v = parse(r#"{"a": [], "b": {}}"#).unwrap();
        let s = v.to_jsonc();
        assert_eq!(s, r#"{"a":[],"b":{}}"#);
    }
}
