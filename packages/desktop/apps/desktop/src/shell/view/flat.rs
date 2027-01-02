//! Flat shell column headers (`Windows`, side tabs, wide window): each column starts at the
//! window's top edge with its own 36 pt row and a 1 pt rule underneath; the main column's header
//! carries the session identity and the review toggle, the sidebar's carries the app menu and
//! sidebar toggle, and the right column's header is the side pane's tab strip.

use super::*;

/// Right padding inside the main column header: the review toggle sits 12 pt from the column's
/// right edge (or 12 pt left of the native caption buttons when the main column reaches the
/// window's right edge).
pub(super) const FLAT_ROW_PAD: f32 = 12.0;

/// Leading padding of a column header: lines the app menu glyph up with the sidebar icons.
const FLAT_LEAD: f32 = sidebar::INSET_START - 2.0;

/// Whether the right column currently holds width on screen: an open side panel, its closing or
/// opening flight, or a panel leaving Focus Mode back to Split.
pub(super) fn side_column_shown(s: &App) -> bool {
    if s.active_session_id().is_none() || s.settings_open() {
        return false;
    }
    if s.side_open() || crate::panels::leaving_panel_w(s).is_some() {
        return true;
    }
    s.kernel
        .slots
        .try_untracked(&crate::panels::SIDE)
        .is_some_and(|st| st.is_side_flying())
}

#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
fn app_menu(s: &App, p: &Pal) -> Option<El> {
    Some(crate::app_menu::button(s, p).motion(GLIDE))
}

#[cfg(any(target_os = "macos", target_arch = "wasm32"))]
fn app_menu(_s: &App, _p: &Pal) -> Option<El> {
    None
}

/// The flat main column's frame: flush, square and unshadowed from the window's top edge to its
/// foot.
pub(super) fn surface(frame: El, p: &Pal) -> El {
    frame.transition(rune::Transition::none()).grow(1.0).shrink().min_w(0.0).min_h(0.0).h_full().fill(p.bg_base)
}

/// The flat main column: its 36 pt header row, its 1 pt rule, then the page.
pub(super) fn main_column(s: &App, p: &Pal, cx: &Cx<App>, page: El) -> El {
    let top = main_top_row(s, p, cx);
    col().key("panel-frame").child(top).child(rune::rule(1.0, p.border)).child(page.grow(1.0).w_full().min_h(0.0))
}

/// `window-body`'s pinned slot layers: upstream the drag inset above the panels; the flat shell's
/// column rows drag the window themselves, so nothing overlays their controls.
pub(super) fn body_pins(flat: bool) -> El {
    let drag = (!flat).then(|| {
        let (left, right) = chrome().physical_chrome_insets();
        el().key("drag-inset").pin(Some(left), Some(0.0), Some(right), None).h(chrome().chrome_top()).window_drag_thresholded().unmirrored()
    });
    el().key("window-body-pins").children(drag)
}

/// The left column's 36 pt header: the app menu and the sidebar toggle, moving the window in
/// the empty space between and around them.
pub(super) fn sidebar_top_row(s: &App, p: &Pal, open: bool) -> El {
    let ch = chrome();
    let mut bar = row()
        .key("flat-sidebar-top")
        .w_full()
        .h(ch.row_h)
        .pl(FLAT_LEAD)
        .pr(8.0)
        .gap(titlebar::TITLEBAR_GAP)
        .center_y()
        .window_drag_thresholded();
    if let Some(menu) = app_menu(s, p) {
        bar = bar.child(menu);
    }
    bar.child(sidebar::toggle_button(s, p, open, false))
}

/// The main column's 36 pt header. Session pages show the routed session's identity header
/// (crumbs, title, status, usage ring, details) with the review toggle at the column's right
/// edge; every other page shows the plugin titlebar items. With the sidebar collapsed, the app
/// menu and sidebar toggle join the row's leading edge.
pub(super) fn main_top_row(s: &App, p: &Pal, cx: &Cx<App>) -> El {
    let ch = chrome();
    let open = *s.sidebar_open && s.shows_sidebar();
    let side_shown = side_column_shown(s);
    // Only a main column that reaches the window's right edge keeps the caption buttons clear.
    let pad_r = FLAT_ROW_PAD + if side_shown { 0.0 } else { ch.caption_w };
    let mut bar = row()
        .key("flat-main-top")
        .w_full()
        .h(ch.row_h)
        .pr(pad_r)
        .gap(titlebar::TITLEBAR_GAP)
        .center_y()
        .window_drag_thresholded();
    if !open {
        bar = bar.pl(FLAT_LEAD);
        if let Some(menu) = app_menu(s, p) {
            bar = bar.child(menu);
        }
        bar = bar.child(sidebar::toggle_button(s, p, false, false));
    } else if titlebar::session_in_titlebar(s) {
        // Crumbs sit 10 pt in from the main column's left edge, as they did inside the panel.
        bar = bar.pl(10.0);
    }
    if titlebar::session_in_titlebar(s) {
        if let Some(header) = super::session::titlebar_header(s, p, 0.0) {
            bar = bar.child(el().key("flat-session-slot").grow(1.0).min_w(0.0).h(ch.row_h).child(header));
        } else {
            bar = bar.child(spacer());
        }
        if let Some(items) = crate::plugin_host::titlebar_items(s, p) {
            bar = bar.child(items);
        }
        if let Some(toggle) = crate::panels::view::side_toggle(s, p) {
            let button = match s.active_session_id() {
                Some(id) if !crate::panels::view::toggle_in_strip(s) => {
                    rune_kit::ScrollBar::scroll_bar_hover(toggle.el, &format!("scroll-{id}"))
                }
                _ => toggle.el,
            };
            bar = bar.child(crate::shell::focus_mode::wrap_side_toggle(s, p, cx, button, 4.0, 0.0, toggle.resizing));
        }
    } else {
        bar = bar.child(spacer());
        if let Some(items) = crate::plugin_host::titlebar_items(s, p) {
            bar = bar.child(items);
        }
    }
    bar
}
