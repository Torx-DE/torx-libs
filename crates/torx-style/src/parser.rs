//! Stylesheet parsing (tokenizer + rule parser).

use crate::diagnostics::{Diagnostics, Severity};
use crate::keyframes::{KeyframeStop, Keyframes};
use crate::properties::Property;
use crate::selectors::{parse_selector, Selector};
use crate::values::{parse_length, Value};
use crate::variables::VarScope;

/// One parsed rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub selector: Selector,
    /// (property name, parsed value)
    pub declarations: Vec<(String, Value)>,
    /// Source line for diagnostics.
    pub line: u32,
}

/// A parsed stylesheet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
    pub keyframes: Vec<Keyframes>,
    /// Root custom properties from `:root { --x: ... }` blocks.
    pub root_vars: VarScope,
    pub diagnostics: Diagnostics,
}

/// Parse a stylesheet. Invalid rules are skipped with a diagnostic; valid
/// rules always apply (progressive parsing, never a hard failure).
pub fn parse_stylesheet(css: &str) -> Stylesheet {
    let mut sheet = Stylesheet::default();
    let mut vars = VarScope::new();
    let mut rules = Vec::new();
    parse_block(css, &mut sheet, &mut vars, &mut rules, true);
    sheet.rules = rules;
    sheet.root_vars = vars;
    sheet
}

/// Parse a top-level or nested block. `collect_vars` fills root vars too.
fn parse_block(
    css: &str,
    sheet: &mut Stylesheet,
    vars: &mut VarScope,
    rules: &mut Vec<Rule>,
    top_level: bool,
) {
    let chars: Vec<char> = css.chars().collect();
    let mut i = 0;
    let line_of = |idx: usize| -> u32 { chars[..idx.min(chars.len())].iter().filter(|&&c| c == '\n').count() as u32 + 1 };

    while i < chars.len() {
        skip_ws_and_comments(&chars, &mut i);
        if i >= chars.len() {
            break;
        }
        if chars[i] == '@' {
            // @keyframes (only at-rule supported in phase 1)
            let start = i;
            while i < chars.len() && chars[i] != '{' {
                i += 1;
            }
            let header: String = chars[start..i].iter().collect();
            let header = header.trim().to_string();
            if let Some(name) = header.strip_prefix("@keyframes") {
                let name = name.trim().to_string();
                let body = read_balanced(&chars, &mut i);
                if let Some(kf) = parse_keyframes(&name, &body, &mut sheet.diagnostics, line_of(start)) {
                    sheet.keyframes.push(kf);
                }
            } else {
                sheet.diagnostics.push(
                    Severity::Warning,
                    line_of(start),
                    format!("unsupported at-rule {header:?} (only @keyframes in phase 1)"),
                );
                let _ = read_balanced(&chars, &mut i);
            }
            continue;
        }
        // Regular rule: selector { declarations }
        let sel_start = i;
        while i < chars.len() && chars[i] != '{' {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let sel_text: String = chars[sel_start..i].iter().collect();
        let sel_text = sel_text.trim().to_string();
        let line = line_of(sel_start);
        let body = read_balanced(&chars, &mut i);

        let Some(selector) = parse_selector(&sel_text) else {
            sheet.diagnostics.push(
                Severity::Error,
                line,
                format!("unsupported selector {sel_text:?}"),
            );
            continue;
        };

        let (decls, subrules) = parse_declarations(&body, vars, &mut sheet.diagnostics, line);
        if top_level {
            if let Some((name, _)) = decls.iter().find(|(n, _)| n == "--data-mode-gate") {
                let _ = name;
            }
        }
        if !decls.is_empty() {
            rules.push(Rule { selector, declarations: decls, line });
        }
        // Nested rules are not part of phase 1: report if found.
        for nested in subrules {
            sheet.diagnostics.push(
                Severity::Error,
                nested.0,
                format!("nested rule {:?} is not supported in phase 1", nested.1),
            );
        }
    }
}

/// Skip whitespace and /* */ comments.
fn skip_ws_and_comments(chars: &[char], i: &mut usize) {
    loop {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
        if *i + 1 < chars.len() && chars[*i] == '/' && chars[*i + 1] == '*' {
            *i += 2;
            while *i + 1 < chars.len() && !(chars[*i] == '*' && chars[*i + 1] == '/') {
                *i += 1;
            }
            *i = (*i + 2).min(chars.len());
            continue;
        }
        break;
    }
}

/// Read a balanced `{ ... }` body starting at `i` (which must point at
/// `{`). Advances `i` past the closing brace. Returns the inner text.
fn read_balanced(chars: &[char], i: &mut usize) -> String {
    if *i >= chars.len() || chars[*i] != '{' {
        return String::new();
    }
    let mut depth = 0usize;
    let start = *i + 1;
    while *i < chars.len() {
        if chars[*i] == '{' {
            depth += 1;
        } else if chars[*i] == '}' {
            depth -= 1;
            if depth == 0 {
                let inner: String = chars[start..*i].iter().collect();
                *i += 1;
                return inner;
            }
        }
        *i += 1;
    }
    chars[start..].iter().collect()
}

/// Declaration value tokenizer: splits on `;` respecting parens/strings.
fn split_declarations(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth: usize = 0;
    let mut cur = String::new();
    let mut in_str: Option<char> = None;
    for c in body.chars() {
        match in_str {
            Some(q) => {
                cur.push(c);
                if c == q {
                    in_str = None;
                }
            }
            None => match c {
                '"' | '\'' => {
                    in_str = Some(c);
                    cur.push(c);
                }
                '(' => {
                    depth += 1;
                    cur.push(c);
                }
                ')' => {
                    depth = depth.saturating_sub(1);
                    cur.push(c);
                }
                ';' if depth == 0 => {
                    out.push(std::mem::take(&mut cur));
                }
                _ => cur.push(c),
            },
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

type SubRule = (u32, String);

/// Parse declarations inside a rule body. Also fills custom properties.
fn parse_declarations(
    body: &str,
    vars: &mut VarScope,
    diags: &mut Diagnostics,
    line: u32,
) -> (Vec<(String, Value)>, Vec<SubRule>) {
    let mut decls = Vec::new();
    let mut subrules: Vec<SubRule> = Vec::new();
    for raw in split_declarations(body) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Nested rule detection: contains '{' → unsupported in phase 1.
        if trimmed.contains('{') {
            subrules.push((line, trimmed.to_string()));
            continue;
        }
        let Some((name, value)) = trimmed.split_once(':') else {
            diags.push(Severity::Error, line, format!("declaration without ':', {trimmed:?}"));
            continue;
        };
        let name = name.trim().to_string();
        let value_text = value.trim().to_string();

        if name.starts_with("--") {
            if let Some(v) = parse_value(&value_text, diags, line) {
                vars.set_root(name.clone(), v);
            }
            continue;
        }

        if Property::is_later_phase(&name) {
            diags.push(Severity::Info, line, format!("{name} is planned for a later phase; dropped"));
            continue;
        }
        if !Property::is_known(&name) {
            diags.push(Severity::Warning, line, format!("unknown property {name:?}; dropped"));
            continue;
        }

        match parse_value(&value_text, diags, line) {
            Some(v) => decls.push((name, v)),
            None => diags.push(Severity::Warning, line, format!("invalid value for {name}: {value_text:?}")),
        }
    }
    (decls, subrules)
}

/// Parse one declaration value into a [`Value`].
pub fn parse_value(text: &str, diags: &mut Diagnostics, line: u32) -> Option<Value> {
    let text = text.trim();
    // var(--x, fallback)
    if let Some(rest) = text.strip_prefix("var(") {
        let inner = rest.strip_suffix(')')?;
        let mut parts = split_top_comma(inner);
        let name = parts.remove(0).trim().trim_start_matches("--").to_string();
        let fallback = if parts.is_empty() {
            None
        } else {
            let f = parts.join(",");
            parse_value(f.trim(), diags, line).map(Box::new)
        };
        return Some(Value::Var(name, fallback));
    }
    if let Some(c) = crate::color::Color::parse(text) {
        return Some(Value::Color(c));
    }
    if let Some(l) = parse_length(text) {
        return Some(l);
    }
    if text.contains(' ') || text.contains(',') {
        // Multi-part values (padding/margin/border lists).
        let tokens: Vec<Value> = text
            .split_whitespace()
            .filter_map(|t| {
                let t = t.trim_end_matches(',');
                parse_length(t).or_else(|| crate::color::Color::parse(t).map(Value::Color))
            })
            .collect();
        if !tokens.is_empty() {
            return Some(Value::List(tokens));
        }
    }
    Some(Value::Keyword(text.to_string()))
}

fn split_top_comma(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth: usize = 0;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(c);
            }
            ',' if depth == 0 => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn parse_keyframes(
    name: &str,
    body: &str,
    diags: &mut Diagnostics,
    line: u32,
) -> Option<Keyframes> {
    let mut stops = Vec::new();
    // Split body into "selector { decls }" segments.
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        skip_ws_and_comments(&chars, &mut i);
        if i >= chars.len() {
            break;
        }
        let sel_start = i;
        while i < chars.len() && chars[i] != '{' {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let sel: String = chars[sel_start..i].iter().collect();
        let inner = read_balanced(&chars, &mut i);
        let percent = match sel.trim() {
            "from" => 0.0,
            "to" => 100.0,
            t => t.trim_end_matches('%').trim().parse::<f32>().ok()?,
        };
        let mut vars = VarScope::new();
        let (decls, _) = parse_declarations(&inner, &mut vars, diags, line);
        stops.push(KeyframeStop { percent, declarations: decls });
    }
    if stops.is_empty() {
        diags.push(Severity::Warning, line, format!("@keyframes {name} has no stops"));
        return None;
    }
    Some(Keyframes { name: name.to_string(), stops })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selectors::NodeInfo;

    struct TestNode {
        id: Option<String>,
    }

    impl NodeInfo for TestNode {
        fn style_id(&self) -> Option<&str> {
            self.id.as_deref()
        }
        fn style_classes(&self) -> &[String] {
            &[]
        }
        fn style_attr(&self, _name: &str) -> Option<&str> {
            None
        }
        fn style_type(&self) -> &str {
            "test"
        }
    }

    #[test]
    fn parses_rules_and_values() {
        let css = r#"
            :root { --bg: rgba(20, 20, 24, 0.72); --radius: 14px; }
            #topbar { background: var(--bg); color: #e8e8ee; font-size: 13px; }
            #dock .item:hover { opacity: 0.9; transition: transform 120ms ease-out; }
        "#;
        let sheet = parse_stylesheet(css);
        // The :root rule only sets custom properties, which live in
        // sheet.root_vars and produce no declarations.
        assert_eq!(sheet.rules.len(), 2, "got rules {:?}", sheet.rules);
        assert!(sheet.root_vars.resolve(&crate::values::Value::Var("bg".into(), None)).is_some());
        assert!(sheet.diagnostics.items.is_empty(), "diags: {}", sheet.diagnostics.render());
    }

    #[test]
    fn reports_unknown_property() {
        let sheet = parse_stylesheet("#dock { frobnicate: yes; }");
        assert!(sheet.rules.is_empty());
        assert_eq!(sheet.diagnostics.items.len(), 1);
        assert!(sheet.diagnostics.render().contains("unknown property"));
    }

    #[test]
    fn later_phase_is_info() {
        let sheet = parse_stylesheet("#dock { box-shadow: 0 2px 8px black; }");
        assert!(sheet.rules.is_empty());
        assert_eq!(sheet.diagnostics.items[0].severity, Severity::Info);
    }

    #[test]
    fn unsupported_selector_is_error() {
        let sheet = parse_stylesheet("#dock::before { color: red; }");
        assert!(sheet.rules.is_empty());
        assert!(sheet.diagnostics.has_errors());
    }

    #[test]
    fn parses_keyframes() {
        let css = r#"
            @keyframes pop { from { opacity: 0; } to { opacity: 1; } }
            #dock { animation: pop 250ms ease-out; }
        "#;
        let sheet = parse_stylesheet(css);
        assert_eq!(sheet.keyframes.len(), 1);
        assert_eq!(sheet.keyframes[0].stops.len(), 2);
        assert_eq!(sheet.rules.len(), 1);
        // The shorthand is resolved into an AnimationRef by `compute`:
        let matched = crate::cascade::collect(
            &[&TestNode { id: Some("dock".into()) }],
            crate::cascade::NodeState::default(),
            &sheet.rules,
        );
        let style = crate::computed::compute(&matched, &sheet.root_vars, 0.0);
        assert_eq!(style.animation.as_ref().map(|a| a.name.as_str()), Some("pop"));
        assert_eq!(style.animation.as_ref().map(|a| a.duration_ms), Some(250));
    }

    #[test]
    fn multi_value_padding() {
        let sheet = parse_stylesheet("#dock { padding: 6px 8px; }");
        let v = &sheet.rules[0].declarations[0].1;
        match v {
            Value::List(items) => assert_eq!(items.len(), 2),
            other => panic!("expected list, got {other:?}"),
        }
    }
}
