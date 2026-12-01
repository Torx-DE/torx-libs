//! Cross-crate integration checks: the model, layout engine and config
//! agree on the same vocabulary.

use torx_model::{Mode, WindowState};
use torx_config::Config;

#[test]
fn dock_mode_end_to_end() {
    // A tiny session: three windows on space 1, focus order exercised,
    // config keymap compiles.
    let mut store = torx_model::WindowStore::new();
    let a = store.allocate_id();
    let b = store.allocate_id();
    let c = store.allocate_id();
    store.insert(WindowState::new(a, "foot", "foot", 1, 1));
    store.insert(WindowState::new(b, "firefox", "Firefox", 1, 2));
    store.insert(WindowState::new(c, "code", "Code", 2, 3));
    assert_eq!(store.on_workspace(1).len(), 2);

    let area = torx_layout::Rect::new(0, 28, 1920, 1000);
    let mut engine = torx_layout::floating::FloatingEngine::new();
    let ra = engine.add_cascaded(a, area, None);
    let rb = engine.add_cascaded(b, area, None);
    assert!(area.contains_rect(ra));
    assert!(area.contains_rect(rb));
    assert_ne!(ra, rb, "cascade separates windows");

    engine.minimize(a);
    assert_eq!(engine.focused(), Some(b));

    let cfg = Config::default();
    let keymap = torx_config::keybinds::defaults();
    assert!(keymap.iter().any(|k| k.action == torx_config::keybinds::Action::Close));
    assert_eq!(Mode::from_id(&cfg.default_mode), Some(Mode::Dock));
}

#[test]
fn stylesheet_styles_the_dock() {
    let sheet = torx_style::parser::parse_stylesheet(
        "#dock { background: rgba(30,30,36,0.72); border-radius: 16px; }",
    );
    assert!(!sheet.rules.is_empty());
    assert!(!sheet.diagnostics.has_errors(), "{}", sheet.diagnostics.render());
}
