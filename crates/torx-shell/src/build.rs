//! Shell assembly: state + config + theme -> surfaces with paint lists.
//! Per frame: build tree from state, cascade the stylesheet, lay out,
//! flatten to paint commands. Rebuilding everything is deliberately
//! simple and cheap at shell scale.

use torx_layout::{Rect, Size};
use torx_style::cascade::NodeState;
use torx_style::parser::{parse_stylesheet, Stylesheet};

use crate::layout::{layout_tree, paint_tree, style_tree, MeasureCtx};
use crate::state::{Overlay, ShellState};
use crate::surface::{ShellSurface, SurfaceKind};
use crate::tree::{Axis, CrossAlign, Justify, WidgetNode};
use crate::widgets;

/// Height of the top bar in logical pixels; the compositor reserves this
/// much at the top of the screen for windows. A test keeps it in sync
/// with the `#topbar { height }` rule of the theme.
pub const TOPBAR_HEIGHT: i32 = 40;

/// The compiled-in theme. A user `style.css` is merged after this one, so
/// user rules override by cascade order.
pub const DEFAULT_THEME_CSS: &str = r#"
:root {
    --bar-bg: rgba(14, 18, 28, 0.90);
    --surface: rgba(26, 32, 46, 0.96);
    --fg: #f2f5fa;
    --fg-dim: #9aa5bd;
    --accent: #7aa2f7;
    --border: rgba(255, 255, 255, 0.10);
    --radius: 14px;
}

#topbar {
    background: var(--bar-bg);
    color: var(--fg);
    height: 40px;
    font-size: 14px;
    border: 1px solid var(--border);
    padding: 0 12px;
}

#topbar .logo { width: 26px; height: 26px; }
#topbar #app-name { color: var(--fg); font-weight: 500; }

#spaces { gap: 8px; }
#spaces .pill { width: 10px; height: 10px; background: rgba(255, 255, 255, 0.30); border-radius: 5px; }
#spaces .pill.active { background: var(--accent); }

#topbar #clock { color: var(--fg); font-size: 14px; }
#topbar .status { color: var(--fg-dim); font-size: 13px; }

#dock {
    background: var(--surface);
    color: var(--fg);
    border: 1px solid var(--border);
    border-radius: 18px;
    padding: 8px;
}

#dock .dock-item {
    width: 52px;
    height: 52px;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 4px;
}

#dock .dock-item:hover { background: rgba(255, 255, 255, 0.16); }

#dock .dot {
    width: 5px;
    height: 5px;
    background: var(--accent);
    border-radius: 2px;
}

#dock .dot.dim { background: var(--fg-dim); }

/* Spotlight sits above center, like macOS (wrapper carries the id). */
#launcher-wrap { padding-bottom: 240px; }

/* Top-left app menu */
#menu-root { padding: 48px 0 0 10px; }
/* One pad width per slot so the dropdown panel appears under its own
   topbar title. */
#appmenu-bar-space { width: 100%; height: 42px; }
#appmenu-panel {
    width: 190px;
    background: rgba(16, 21, 38, 0.97);
    border: 1px solid rgba(122, 162, 247, 0.22);
    border-radius: 12px;
    padding: 6px;
    margin-top: 2px;
}

#menu-panel {
    width: 240px;
    background: rgba(16, 21, 38, 0.97);
    border: 1px solid rgba(122, 162, 247, 0.22);
    border-radius: 12px;
    padding: 6px;
    gap: 2px;
}
.menu-row { width: 228px; height: 34px; padding: 0 14px; border-radius: 8px; color: var(--fg); }
.menu-sep { height: 1px; margin: 4px 8px; background: rgba(255, 255, 255, 0.10); }

/* About window */
#about-panel {
    width: 460px;
    background: rgba(16, 21, 38, 0.98);
    border: 1px solid rgba(122, 162, 247, 0.25);
    border-radius: 20px;
    padding: 30px;
}
/* System settings (KDE-systemsettings-style skeleton) */
#settings-panel {
    width: 760px;
    background: rgba(16, 21, 38, 0.98);
    border: 1px solid rgba(122, 162, 247, 0.25);
    border-radius: 20px;
    padding: 24px;
}
#settings-header { width: 712px; justify-content: space-between; }
#settings-name { color: var(--fg); }
#settings-close { width: 90px; height: 30px; }
#settings-body { width: 712px; }
#settings-sidebar {
    width: 210px;
    background: rgba(255, 255, 255, 0.04);
    border-radius: 12px;
    padding: 6px;
    gap: 2px;
}
.settings-cat { width: 198px; height: 34px; padding: 0 12px; border-radius: 8px; color: var(--fg); }
.settings-cat-active { background: rgba(122, 162, 247, 0.22); color: var(--fg-bright, #e6ecff); }
#settings-content { width: 480px; }
#settings-title { color: var(--fg); }
#settings-note { color: var(--fg-dim); }
.settings-row {
    height: 40px;
    padding: 0 14px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.05);
    color: var(--fg);
}
#settings-skeleton-note { color: var(--fg-dim); }

#about-name { color: var(--fg); }
#about-version { color: var(--fg-dim); }
#about-tagline { color: var(--fg); }
#about-copy { color: var(--fg-dim); }

#launcher {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 14px;
    gap: 6px;
    width: 560px;
}

#launcher .search { height: 44px; width: 528px; padding: 0 6px; font-size: 20px; color: var(--fg); }
#launcher .row { height: 44px; width: 528px; padding: 0 12px; border-radius: 10px; }
#launcher .selected { background: rgba(122, 162, 247, 0.45); }
#launcher .selected .name { color: #ffffff; }
#launcher .name { color: var(--fg); font-size: 15px; }
#launcher .comment { color: var(--fg-dim); font-size: 12px; }
#launcher .empty { color: var(--fg-dim); font-size: 14px; }

#mode-picker {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 16px;
    gap: 6px;
    width: 440px;
}

#mode-picker .title { color: var(--fg); font-size: 15px; height: 24px; }
#mode-picker .active { background: rgba(122, 162, 247, 0.30); border-radius: 8px; padding: 6px; }

/* Boot splash: a fully black screen, mark centered, loading ring below. */
#splash {
    background: #000000;
}
#splash #splash-spinner { color: var(--accent); }

/* Dock pill: deeper glass look. */
#dock .dock-item { width: 54px; height: 54px; border-radius: 16px; }

"#;

/// The full frame output: surfaces in paint order (bar under dock, overlays
/// last), each with its paint list.
pub struct ShellFrame {
    pub surfaces: Vec<RenderedSurface>,
}

/// One rendered surface ready for texture upload.
pub struct RenderedSurface {
    pub surface: ShellSurface,
    pub paint: crate::paint::PaintList,
}

/// Measurement context with the compositor-injected text measure.
pub struct ShellEnv<'a> {
    pub measure: MeasureCtx<'a>,
}

/// Build all shell surfaces for this frame.
pub fn build_frame(
    state: &ShellState,
    config: &torx_config::Config,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> ShellFrame {
    let mut surfaces = Vec::new();

    if std::env::var("TORX_NO_WALLPAPER").is_err() {
        if let Some(rendered) = build_wallpaper(output, sheet, env) {
            surfaces.push(rendered);
        }
    }
    if let Some(rendered) = build_bar(state, output, sheet, env) {
        surfaces.push(rendered);
    }
    if let Some(rendered) = build_dock_surface(state, config, output, sheet, env) {
        surfaces.push(rendered);
    }

    if state.splash {
        if let Some(r) = build_splash(state, output, sheet, env) {
            surfaces.push(r);
        }
    }

    match state.overlay {
        Overlay::Launcher => {
            if let Some(r) = build_overlay(
                "launcher",
                SurfaceKind::Launcher,
                widgets::launcher::build(state),
                output,
                sheet,
                env,
            ) {
                surfaces.push(r);
            }
        }
        Overlay::ModePicker => {
            if let Some(r) = build_overlay(
                "mode-picker",
                SurfaceKind::ModePicker,
                widgets::mode_switcher::build(state),
                output,
                sheet,
                env,
            ) {
                surfaces.push(r);
            }
        }
        Overlay::Menu => {
            surfaces.push(build_menu_surface(state, output, sheet, env));
        }
        Overlay::AppMenu(slot) => {
            surfaces.push(build_appmenu_surface(state, slot, output, sheet, env));
        }
        Overlay::About => {
            if let Some(r) = build_overlay(
                "about",
                SurfaceKind::Launcher,
                widgets::about::build(state),
                output,
                sheet,
                env,
            ) {
                surfaces.push(r);
            }
        }
        Overlay::Settings => {
            if let Some(r) = build_overlay(
                "settings",
                SurfaceKind::Launcher,
                widgets::settings::build(state),
                output,
                sheet,
                env,
            ) {
                surfaces.push(r);
            }
        }
        Overlay::None => {}
    }

    ShellFrame { surfaces }
}

/// Style + layout a tree inside `zone`, returning (root, paint list).
fn finish(
    root: WidgetNode,
    zone: Rect,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> (WidgetNode, crate::paint::PaintList) {
    let mut root = root;
    style_tree(&mut root, sheet, NodeState::default());
    layout_tree(&mut root, zone, &env.measure);
    let mut out = crate::paint::PaintList::new();
    paint_tree(&root, &mut out);
    (root, out)
}

/// Full-screen wallpaper: a vertical two-stop gradient painted below
/// windows (and below the bar/dock, so the chrome reads against it).
fn build_wallpaper(
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> Option<RenderedSurface> {
    let zone = Rect::new(0, 0, output.w, output.h);
    // The embedded brand scene fills the output (the icon path scales it
    // cover-style, cropping any aspect mismatch at the edges).
    let node = WidgetNode::new("wallpaper")
        .id("wallpaper")
        .axis(Axis::Vertical)
        .justify(Justify::Center)
        .child(
            WidgetNode::new("item")
                .id("desktop-bg")
                .icon(
                    crate::text::IconSpec::new(
                        "torx-wallpaper",
                        output.w.max(1) as u32,
                    )
                    .box_h(output.h.max(1) as u32)
                    .no_tint(),
                ),
        );
    let (root, mut paint) = finish(node, zone, sheet, env);
    // Fallback base under the image (visible only if it ever fails to load).
    paint.cmds.insert(
        0,
        crate::paint::PaintCmd::GradientV {
            rect: zone,
            top: torx_style::Color::rgb(21, 32, 58),
            bottom: torx_style::Color::rgb(10, 12, 20),
        },
    );
    Some(RenderedSurface {
        surface: ShellSurface {
            id: "wallpaper".into(),
            kind: SurfaceKind::Background,
            zone,
            paint_area: zone,
            root,
            overlay: false,
        },
        paint,
    })
}

fn build_bar(
    state: &ShellState,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> Option<RenderedSurface> {
    const BAR_H: u32 = 40;
    let zone = Rect::new(0, 0, output.w, BAR_H);

    let mut bar = WidgetNode::new("bar")
        .id("topbar")
        .axis(Axis::Horizontal)
        .gap(8.0);

    bar = bar.child(widgets::logo::build(state));
    if let Some(app) = widgets::app_name::build(state) {
        bar = bar.child(app);
    }
    if let Some(menu) = widgets::app_menu::build(state) {
        bar = bar.child(menu);
    }

    // Centered spaces: two grow-1 spacers.
    bar = bar
        .child(WidgetNode::new("spacer").grow(1.0))
        .child(widgets::workspaces::build(state))
        .child(WidgetNode::new("spacer").grow(1.0));

    if let Some(bat) = widgets::battery::build(state) {
        bar = bar.child(bat);
    }
    if let Some(net) = widgets::network::build(state) {
        bar = bar.child(net);
    }
    if let Some(bell) = widgets::notifications::build(state) {
        bar = bar.child(bell);
    }
    bar = bar.child(widgets::clock::build(state));

    let (root, paint) = finish(bar, zone, sheet, env);
    Some(RenderedSurface {
        surface: ShellSurface {
            id: "topbar".into(),
            kind: SurfaceKind::Bar,
            zone,
            paint_area: zone,
            root,
            overlay: false,
        },
        paint,
    })
}

fn build_dock_surface(
    state: &ShellState,
    config: &torx_config::Config,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> Option<RenderedSurface> {
    let _ = config; // icon sizes come from the theme in v0.1
    let items = widgets::dock::build(state);
    if items.children.is_empty() {
        return None;
    }
    const DOCK_ZONE_H: u32 = 100;
    let zone = Rect::new(0, output.h as i32 - DOCK_ZONE_H as i32, output.w, DOCK_ZONE_H);

    // A plain wrapper fills the zone and centers the pill; the pill
    // itself keeps the #dock styling (bg, border, radius, padding).
    let pill = WidgetNode::new("dock-pill")
        .id("dock")
        .child(items)
        .axis(Axis::Horizontal);
    let wrap = WidgetNode::new("dock-wrap")
        .axis(Axis::Horizontal)
        .justify(Justify::Center)
        .child(pill);

    let (root, paint) = finish(wrap, zone, sheet, env);
    Some(RenderedSurface {
        surface: ShellSurface {
            id: "dock".into(),
            kind: SurfaceKind::Dock,
            zone,
            paint_area: zone,
            root,
            overlay: false,
        },
        paint,
    })
}

/// An app menu dropdown: full-screen root, the panel pinned under the
/// bar, shifted right per menu slot (0 File ... 4 Help).
fn build_appmenu_surface(
    state: &ShellState,
    slot: usize,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> RenderedSurface {
    let zone = Rect::new(0, 0, output.w, output.h);
    let panel = widgets::app_menu::dropdown(slot);
    // The dropdown aligns under its topbar title using the MEASURED
    // title x position (the compositor fills state.menu_offsets after
    // the topbar layout pass).
    let offset = state
        .menu_offsets
        .get(slot)
        .copied()
        .unwrap_or(12.0 + slot as f32 * 62.0);
    let root = WidgetNode::new("stack")
        .id("appmenu-root")
        .axis(Axis::Vertical)
        .justify(Justify::Start)
        .cross_align(CrossAlign::Start)
        .child(
            WidgetNode::new("spacer")
                .id("appmenu-bar-space")
                .grow(0.0),
        )
        .child(
            WidgetNode::new("stack")
                .id("appmenu-row")
                .axis(Axis::Horizontal)
                .cross_align(CrossAlign::Start)
                .padding_left(offset)
                .child(panel),
        );
    let (root, paint) = finish(root, zone, sheet, env);
    RenderedSurface {
        surface: ShellSurface {
            id: "appmenu".into(),
            kind: SurfaceKind::Launcher,
            zone,
            paint_area: zone,
            root,
            overlay: true,
        },
        paint,
    }
}

fn build_menu_surface(
    _state: &ShellState,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> RenderedSurface {
    let zone = Rect::new(0, 0, output.w, output.h);
    let (root, paint) = finish(widgets::menu::build(_state), zone, sheet, env);
    RenderedSurface {
        surface: ShellSurface {
            id: "app-menu".into(),
            kind: SurfaceKind::Launcher,
            zone,
            paint_area: zone,
            root,
            overlay: true,
        },
        paint,
    }
}

/// The boot splash: full-screen, fully black, mark centered with the
/// loading ring below (doc section 8.5, per-frame animation).
fn build_splash(
    state: &ShellState,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> Option<RenderedSurface> {
    let zone = Rect::new(0, 0, output.w, output.h);
    let (root, paint) = finish(widgets::splash::build(state), zone, sheet, env);
    Some(RenderedSurface {
        surface: ShellSurface {
            id: "splash".into(),
            kind: SurfaceKind::Splash,
            zone,
            paint_area: zone,
            root,
            overlay: true,
        },
        paint,
    })
}

fn build_overlay(
    id: &str,
    kind: SurfaceKind,
    panel: WidgetNode,
    output: Size,
    sheet: &Stylesheet,
    env: &ShellEnv<'_>,
) -> Option<RenderedSurface> {
    let zone = Rect::new(0, 0, output.w, output.h);
    // Full-screen wrapper centers the panel; it must NOT carry the
    // panel's id (`#launcher { width: 560px; background }` would style
    // the whole screen). The wrapper carries a derived id so CSS can
    // reposition per overlay.
    let wrap = WidgetNode::new("overlay-wrap")
        .id(&format!("{id}-wrap"))
        .axis(Axis::Vertical)
        .justify(Justify::Center)
        .child(
            WidgetNode::new("overlay-center")
                .axis(Axis::Horizontal)
                .justify(Justify::Center)
                .child(panel),
        );
    let (root, paint) = finish(wrap, zone, sheet, env);
    Some(RenderedSurface {
        surface: ShellSurface {
            id: id.into(),
            kind,
            zone,
            paint_area: zone,
            root,
            overlay: true,
        },
        paint,
    })
}

/// Parse the default theme (used when no user stylesheet exists).
pub fn default_stylesheet() -> Stylesheet {
    parse_stylesheet(DEFAULT_THEME_CSS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{DockItem, LauncherEntry};

    #[test]
    fn topbar_height_constant_matches_theme_css() {
        let rule = DEFAULT_THEME_CSS
            .split("#topbar {")
            .nth(1)
            .and_then(|r| r.split('}').next())
            .expect("theme has a #topbar rule");
        assert!(rule.contains(&format!("height: {}px", TOPBAR_HEIGHT)), "{rule}");
    }

    fn measure(text: &str, size: f32) -> Size {
        Size::new(text.len() as u32 * 7, size as u32 + 2)
    }

    fn env() -> ShellEnv<'static> {
        ShellEnv { measure: MeasureCtx { measure_text: &measure } }
    }

    fn config() -> torx_config::Config {
        torx_config::Config::default()
    }

    fn foot_item() -> DockItem {
        DockItem {
            app_id: "foot".into(),
            name: "Foot".into(),
            icon: "foot".into(),
            running: false,
            windows: 0,
            focused_window: None,
            has_minimized: false,
        }
    }

    #[test]
    fn bar_and_dock_build() {
        let mut state = ShellState::default();
        state.clock_text = "Mon 29 Nov  12:34".into();
        state.focused_app = Some("Foot".into());
        state.dock_items = vec![foot_item()];
        let sheet = default_stylesheet();
        let frame = build_frame(&state, &config(), Size::new(1920, 1080), &sheet, &env());
        assert_eq!(frame.surfaces.len(), 3, "wallpaper + bar + dock");
        let bar = &frame.surfaces[1];
        assert_eq!(bar.surface.zone.h, 40);
        let dock = &frame.surfaces[2];
        assert_eq!(dock.surface.zone.y, 1080 - 100);
    }

    #[test]
    fn launcher_overlay_only_when_open() {
        let mut state = ShellState::default();
        state.dock_items = vec![foot_item()];
        state.overlay = Overlay::Launcher;
        state.launcher_query = "foot".into();
        state.launcher_results = vec![LauncherEntry {
            app_id: "foot".into(),
            name: "Foot".into(),
            icon: "foot".into(),
            comment: "simple terminal".into(),
        }];
        let sheet = default_stylesheet();
        let frame = build_frame(&state, &config(), Size::new(1920, 1080), &sheet, &env());
        let kinds: Vec<_> = frame.surfaces.iter().map(|s| s.surface.kind).collect();
        assert!(kinds.contains(&SurfaceKind::Launcher));
        assert_eq!(frame.surfaces.len(), 4, "wallpaper + bar + dock + launcher");
    }

    #[test]
    fn paint_list_non_empty() {
        let mut state = ShellState::default();
        state.clock_text = "12:34".into();
        state.dock_items = vec![foot_item()];
        let sheet = default_stylesheet();
        let frame = build_frame(&state, &config(), Size::new(800, 600), &sheet, &env());
        for s in &frame.surfaces {
            assert!(!s.paint.is_empty(), "surface {} painted nothing", s.surface.id);
        }
        // Wallpaper: gradient present.
        assert!(matches!(
            frame.surfaces[0].paint.cmds[0],
            crate::paint::PaintCmd::GradientV { .. }
        ));
        // Bar: bg + logo icon + app name + pills + clock text at minimum.
        let bar = &frame.surfaces[1];
        assert!(bar.paint.len() >= 5, "bar paint: {}", bar.paint.len());
    }

    #[test]
    fn dock_item_is_clickable_in_laid_out_tree() {
        let mut state = ShellState::default();
        state.dock_items = vec![foot_item()];
        let sheet = default_stylesheet();
        let frame = build_frame(&state, &config(), Size::new(1000, 800), &sheet, &env());
        let dock = &frame.surfaces[2];
        let item = &dock.surface.root.children[0].children[0].children[0];
        let center = item.rect.center();
        let hit = crate::hit_test::hit_test(&dock.surface.root, center).unwrap();
        assert_eq!(hit.node_id, "dock-foot");
        assert_eq!(hit.action, Some(crate::actions::ShellAction::Launch("foot".into())));
    }

    #[test]
    fn menu_rows_are_clickable_at_top_left() {
        let mut state = ShellState::default();
        state.overlay = crate::state::Overlay::Menu;
        let sheet = default_stylesheet();
        let frame = build_frame(&state, &config(), Size::new(1280, 800), &sheet, &env());
        let menu = frame
            .surfaces
            .iter()
            .find(|s| s.surface.id == "app-menu")
            .expect("menu surface builds when the overlay is open");
        fn dump(n: &crate::tree::WidgetNode, depth: usize) {
            eprintln!("{}{} {} rect={:?}", "  ".repeat(depth), n.type_name, n.id, n.rect);
            for c in &n.children {
                dump(c, depth + 1);
            }
        }
        dump(&menu.surface.root, 0);
        // First row is System Settings.
        let hit = crate::hit_test::hit_test(&menu.surface.root, torx_layout::Point::new(60, 72));
        assert!(
            matches!(hit, Some(h) if matches!(h.action, Some(crate::actions::ShellAction::ShowSettings))),
            "System Settings row must be clickable at (60,72)"
        );
        // Second row is About Torx.
        let hit_about =
            crate::hit_test::hit_test(&menu.surface.root, torx_layout::Point::new(60, 106));
        assert!(
            matches!(hit_about, Some(h) if matches!(h.action, Some(crate::actions::ShellAction::ShowAbout))),
            "About Torx row must be clickable at (60,106)"
        );
    }

    #[test]
    fn dock_pill_is_centered() {
        let mut state = ShellState::default();
        state.dock_items = vec![foot_item()];
        let sheet = default_stylesheet();
        let frame = build_frame(&state, &config(), Size::new(1000, 800), &sheet, &env());
        let dock = &frame.surfaces[2];
        // Pill width: item 54 + dock padding 8*2 = 70. Centered start x:
        let item = &dock.surface.root.children[0].children[0].children[0];
        let pill_x = (1000 - 70) / 2;
        assert_eq!(item.rect.x, pill_x as i32 + 8, "pill centered: {}", item.rect.x);
    }
}
