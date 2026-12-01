//! Cascade and specificity.

use crate::parser::Rule;
use crate::selectors::NodeInfo;

/// Input state used to gate pseudo-class matching.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeState {
    pub hover: bool,
    pub active: bool,
    pub focus: bool,
}

/// One matched declaration with its cascade keys.
#[derive(Debug, Clone, PartialEq)]
pub struct Matched {
    pub name: String,
    pub value: crate::values::Value,
    /// (id count, class count, type count), higher wins.
    pub specificity: (u32, u32, u32),
    /// Rule index for source-order tiebreak.
    pub order: usize,
    /// True when the rule required a pseudo-class that is currently active.
    pub state_gated: bool,
}

/// Match `rules` against a node chain (outermost ancestor first, node
/// last). Returns declarations in cascade order.
pub fn collect(chain: &[&dyn NodeInfo], state: NodeState, rules: &[Rule]) -> Vec<Matched> {
    let mut out = Vec::new();
    for (order, rule) in rules.iter().enumerate() {
        // Pseudo gating: the rightmost compound's pseudo-classes must all
        // be active on the node's state.
        if let Some(last) = rule.selector.compounds.last() {
            let needs_hover = last.iter().any(|p| matches!(p, crate::selectors::SelectorPart::Pseudo(crate::selectors::Pseudo::Hover)));
            let needs_active = last.iter().any(|p| matches!(p, crate::selectors::SelectorPart::Pseudo(crate::selectors::Pseudo::Active)));
            let needs_focus = last.iter().any(|p| matches!(p, crate::selectors::SelectorPart::Pseudo(crate::selectors::Pseudo::Focus)));
            let state_ok = (!needs_hover || state.hover)
                && (!needs_active || state.active)
                && (!needs_focus || state.focus);
            if !state_ok {
                continue;
            }
        }
        if !rule.selector.matches(chain) {
            continue;
        }
        let state_gated = rule
            .selector
            .compounds
            .last()
            .map(|c| {
                c.iter().any(|p| {
                    matches!(p, crate::selectors::SelectorPart::Pseudo(_))
                })
            })
            .unwrap_or(false);
        for (name, value) in &rule.declarations {
            out.push(Matched {
                name: name.clone(),
                value: value.clone(),
                specificity: rule.selector.specificity(),
                order,
                state_gated,
            });
        }
    }
    out.sort_by_key(|m| (m.specificity, m.order, m.state_gated as u32));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{parse_stylesheet, Rule};
    use crate::selectors::parse_selector;
    use crate::values::Value;

    struct N {
        id: Option<String>,
        classes: Vec<String>,
        ty: String,
    }

    impl N {
        fn item() -> Self {
            N { id: Some("dock".into()), classes: vec!["item".into()], ty: "item".into() }
        }
        fn root() -> Self {
            N { id: None, classes: vec![], ty: "root".into() }
        }
        fn dock() -> Self {
            N { id: Some("dock".into()), classes: vec![], ty: "dock".into() }
        }
    }

    impl NodeInfo for N {
        fn style_id(&self) -> Option<&str> {
            self.id.as_deref()
        }
        fn style_classes(&self) -> &[String] {
            &self.classes
        }
        fn style_attr(&self, _name: &str) -> Option<&str> {
            None
        }
        fn style_type(&self) -> &str {
            &self.ty
        }
    }

    fn rules(css: &str) -> Vec<Rule> {
        parse_stylesheet(css).rules
    }

    #[test]
    fn higher_specificity_wins() {
        let rs = rules("#dock { opacity: 1; } .item { opacity: 0.5; }");
        let root = N::root();
        let dock = N::dock();
        let item = N::item();
        let chain: Vec<&dyn NodeInfo> = vec![&root, &dock, &item];
        let m = collect(&chain, NodeState::default(), &rs);
        let op: Vec<_> = m.iter().filter(|x| x.name == "opacity").collect();
        assert_eq!(op.len(), 2);
        let winner = op.last().unwrap();
        assert_eq!(winner.value, Value::Px(1.0), "id rule wins");
    }

    #[test]
    fn hover_gated_rules_require_state() {
        let rs = rules(".item:hover { opacity: 0.2; } .item { opacity: 1; }");
        let item = N::item();
        let chain: Vec<&dyn NodeInfo> = vec![&item];

        let m = collect(&chain, NodeState { hover: false, ..Default::default() }, &rs);
        assert_eq!(m.len(), 1, "hover rule excluded without hover");

        let m = collect(&chain, NodeState { hover: true, ..Default::default() }, &rs);
        assert_eq!(m.len(), 2);
        let winner = m.last().unwrap();
        assert_eq!(winner.value, Value::Px(0.2), "hover rule wins while hovering");
    }

    #[test]
    fn later_rule_wins_on_tie() {
        let rs = rules("#a { color: red; } #a { color: blue; }");
        let n = N { id: Some("a".into()), classes: vec![], ty: "x".into() };
        let m = collect(&[&n], NodeState::default(), &rs);
        let winner = m.iter().filter(|x| x.name == "color").last().unwrap();
        assert_eq!(winner.value, Value::Color(crate::color::Color::rgb(0, 0, 255)));
    }
}
