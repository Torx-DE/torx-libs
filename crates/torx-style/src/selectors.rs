//! Selector matching, including `:root[data-mode]`.

/// One simple selector component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorPart {
    /// A type name (`bar`, `dock`, `item`).
    Type(String),
    Id(String),
    Class(String),
    /// `[attr=value]`.
    Attr(String, String),
    Pseudo(Pseudo),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pseudo {
    Hover,
    Active,
    Focus,
}

/// A compound selector for one element match step. A full selector is a
/// descendant chain: `#dock .item:hover` = [ [id=dock], [class=item, hover] ].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Selector {
    /// Descendant chain, outermost first.
    pub compounds: Vec<Vec<SelectorPart>>,
}

impl Selector {
    pub fn specificity(&self) -> (u32, u32, u32) {
        let mut ids = 0u32;
        let mut classes = 0u32;
        let mut types = 0u32;
        for compound in &self.compounds {
            for part in compound {
                match part {
                    SelectorPart::Id(_) => ids += 1,
                    SelectorPart::Class(_) | SelectorPart::Attr(_, _) | SelectorPart::Pseudo(_) => classes += 1,
                    SelectorPart::Type(_) => types += 1,
                }
            }
        }
        (ids, classes, types)
    }

    /// Match `node` in the context of its ancestor chain (outermost
    /// ancestor first, node last). `node` exposes id/classes/attrs.
    pub fn matches(&self, chain: &[&dyn NodeInfo]) -> bool {
        if self.compounds.is_empty() {
            return false;
        }
        if self.compounds.len() > chain.len() {
            return false;
        }
        // Try to anchor the chain end at the node and walk up. Descendant
        // matching is greedy from the rightmost compound.
        let node = chain[chain.len() - 1];
        if !matches_compound(&self.compounds[self.compounds.len() - 1], node) {
            return false;
        }
        let mut ci = self.compounds.len() - 1; // compound index, from right
        let mut ni = chain.len() - 1; // node index
        while ci > 0 {
            // Find an ancestor matching compounds[ci-1].
            let mut found = false;
            for a in (0..ni).rev() {
                if matches_compound(&self.compounds[ci - 1], chain[a]) {
                    ni = a;
                    ci -= 1;
                    found = true;
                    break;
                }
            }
            if !found {
                return false;
            }
        }
        true
    }
}

/// What the matcher needs from a node.
pub trait NodeInfo {
    fn style_id(&self) -> Option<&str>;
    fn style_classes(&self) -> &[String];
    fn style_attr(&self, name: &str) -> Option<&str>;
    fn style_type(&self) -> &str;
}

fn matches_compound(compound: &[SelectorPart], node: &dyn NodeInfo) -> bool {
    compound.iter().all(|part| match part {
        SelectorPart::Type(t) => node.style_type() == t || t == "*",
        SelectorPart::Id(id) => node.style_id() == Some(id.as_str()),
        SelectorPart::Class(c) => node.style_classes().iter().any(|k| k == c),
        SelectorPart::Attr(name, value) => node.style_attr(name) == Some(value.as_str()),
        SelectorPart::Pseudo(_) => true, // state gating happens in cascade
    })
}

/// Parse one selector string (what appears left of `{`). Supports the
/// documented subset; returns None for unsupported syntax so the parser
/// can emit a diagnostic.
pub fn parse_selector(text: &str) -> Option<Selector> {
    let mut compounds = Vec::new();
    for raw in text.split_whitespace() {
        let mut compound = Vec::new();
        let bytes: Vec<char> = raw.chars().collect();
        let mut i = 0;
        // A compound may start with a type.
        if !bytes.is_empty() && bytes[0].is_ascii_alphanumeric() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '-' || bytes[i] == '_') {
                i += 1;
            }
            compound.push(SelectorPart::Type(bytes[start..i].iter().collect()));
        }
        while i < bytes.len() {
            match bytes[i] {
                '#' => {
                    i += 1;
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '-' || bytes[i] == '_') {
                        i += 1;
                    }
                    if start == i {
                        return None;
                    }
                    compound.push(SelectorPart::Id(bytes[start..i].iter().collect()));
                }
                '.' => {
                    i += 1;
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '-' || bytes[i] == '_') {
                        i += 1;
                    }
                    if start == i {
                        return None;
                    }
                    compound.push(SelectorPart::Class(bytes[start..i].iter().collect()));
                }
                ':' => {
                    i += 1;
                    let start = i;
                    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let name: String = bytes[start..i].iter().collect();
                    let pseudo = match name.as_str() {
                        "hover" => Pseudo::Hover,
                        "active" => Pseudo::Active,
                        "focus" => Pseudo::Focus,
                        "root" => {
                            // `:root` matches the shell root type.
                            compound.push(SelectorPart::Type("root".into()));
                            continue;
                        }
                        _ => return None, // unsupported pseudo → diagnostic upstream
                    };
                    compound.push(SelectorPart::Pseudo(pseudo));
                }
                '[' => {
                    let start = i + 1;
                    let mut j = start;
                    while j < bytes.len() && bytes[j] != ']' {
                        j += 1;
                    }
                    if j >= bytes.len() {
                        return None;
                    }
                    let inner: String = bytes[start..j].iter().collect();
                    i = j + 1;
                    let Some((a, v)) = inner.split_once('=') else { return None; };
                    let attr = a.trim().to_string();
                    let value = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    compound.push(SelectorPart::Attr(attr, value));
                }
                _ => return None,
            }
        }
        if compound.is_empty() {
            return None;
        }
        compounds.push(compound);
    }
    Some(Selector { compounds })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct N {
        id: Option<String>,
        classes: Vec<String>,
        ty: String,
        attrs: HashMap<String, String>,
    }

    impl N {
        fn new(ty: &str) -> Self {
            N { id: None, classes: vec![], ty: ty.into(), attrs: HashMap::new() }
        }

        fn with_id(mut self, id: &str) -> Self {
            self.id = Some(id.into());
            self
        }

        fn with_class(mut self, c: &str) -> Self {
            self.classes.push(c.into());
            self
        }
    }

    impl NodeInfo for N {
        fn style_id(&self) -> Option<&str> {
            self.id.as_deref()
        }
        fn style_classes(&self) -> &[String] {
            &self.classes
        }
        fn style_attr(&self, name: &str) -> Option<&str> {
            self.attrs.get(name).map(String::as_str)
        }
        fn style_type(&self) -> &str {
            &self.ty
        }
    }

    #[test]
    fn parses_id_class_descendant() {
        let s = parse_selector("#dock .item:hover").unwrap();
        assert_eq!(s.compounds.len(), 2);
        assert_eq!(s.specificity(), (1, 2, 0));
    }

    #[test]
    fn parses_root_data_mode() {
        let s = parse_selector(":root[data-mode=dock] #topbar").unwrap();
        assert_eq!(s.compounds.len(), 2);
        assert_eq!(s.compounds[0][0], SelectorPart::Type("root".into()));
        assert_eq!(s.compounds[0][1], SelectorPart::Attr("data-mode".into(), "dock".into()));
    }

    #[test]
    fn matches_descendants() {
        let root = N::new("root").with_class("torx");
        let dock = N::new("dock").with_id("dock");
        let item = N::new("item").with_class("item");
        let chain: Vec<&dyn NodeInfo> = vec![&root, &dock, &item];

        let s = parse_selector("#dock .item").unwrap();
        assert!(s.matches(&chain));

        let s = parse_selector(".torx #dock .item").unwrap();
        assert!(s.matches(&chain));

        let s = parse_selector("#dock .missing").unwrap();
        assert!(!s.matches(&chain));

        let s = parse_selector(".item").unwrap();
        assert!(s.matches(&chain), "rightmost compound can match directly");
    }

    #[test]
    fn attr_matching() {
        let mut root = N::new("root");
        root.attrs.insert("data-mode".into(), "dock".into());
        let chain: Vec<&dyn NodeInfo> = vec![&root];
        let s = parse_selector(":root[data-mode=dock]").unwrap();
        assert!(s.matches(&chain));
        let s = parse_selector(":root[data-mode=tiling]").unwrap();
        assert!(!s.matches(&chain));
    }
}
