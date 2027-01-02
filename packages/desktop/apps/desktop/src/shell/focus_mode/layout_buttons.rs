//! Fixed Split view and Full panel layout buttons for the Windows side-tab session titlebar
//! layout (Experimental › Full panel). Here the hover `side-toggle-tray` is replaced by two
//! always-visible controls: Split view stays in the titlebar left of the review toggle, and Full
//! panel sits at the side panel strip's top-right next to the review toggle. Other layouts keep
//! the hover tray.

use opencode_ui::focus::FocusExt as _;
use opencode_ui::palette::Pal;
use rune::{El, Icon, Tx, el, icon};

use crate::keymap::Bind;
use crate::App;

use super::{PanelLayout, current_layout, set_panel_layout};

/// Whether the pinned layout buttons replace the hover tray in this window (`session_in_titlebar`
/// is already Windows + side tabs + wide + session page + LTR).
pub(crate) fn pinned_layout_buttons(s: &App) -> bool {
    s.settings.full_panel() && crate::view::session_in_titlebar(s)
}

/// Split view button pinned in the titlebar left of the review toggle; highlighted while the
/// side panel is open in Split (not full panel). Returns `None` outside the pinned layout.
pub(crate) fn split_view_button(s: &App, p: &Pal) -> Option<El> {
    pinned_layout_buttons(s).then(|| {
        layout_button(
            p,
            "panel-layout-split",
            &crate::panels::view::LAYOUT_RIGHT_FULL,
            opencode_i18n::t!("rune.panel.split"),
            Bind::PanelSplit,
            current_layout(s) == PanelLayout::Split,
            |s, tx| set_panel_layout(s, PanelLayout::Split, tx),
        )
    })
}

/// Full panel button pinned at the side strip's top-right next to the review toggle slot;
/// highlighted while the full panel is active. Returns `None` outside the pinned layout.
pub(crate) fn full_panel_button(s: &App, p: &Pal) -> Option<El> {
    pinned_layout_buttons(s).then(|| {
        layout_button(
            p,
            "panel-layout-full",
            &crate::panels::view::LAYOUT_FULL,
            opencode_i18n::t!("rune.panel.full"),
            Bind::PanelFull,
            current_layout(s) == PanelLayout::Expanded,
            |s, tx| set_panel_layout(s, PanelLayout::Expanded, tx),
        )
    })
}

/// A 28 × 28 titlebar/strip icon button matching the header actions and review toggle: its
/// tooltip carries the layout name and shortcut, and the active layout gets the pressed wash and
/// base ink.
fn layout_button(
    p: &Pal,
    key: &'static str,
    glyph: &'static Icon,
    label: &'static str,
    bind: Bind,
    active: bool,
    action: fn(&mut App, &mut Tx),
) -> El {
    let button = el()
        .key(key)
        .role("button")
        .label_static(label)
        .help(label)
        .help_keys(bind.keycaps())
        .expanded(active)
        .size(28.0, 28.0)
        .radius(6.0)
        .center()
        .hover(p.hover)
        .press(p.pressed)
        .focus_inset(p)
        .no_window_drag()
        .on_press(move |s: &mut App, tx: &mut Tx| action(s, tx))
        .child(icon(glyph, 16.0).color(if active { p.icon } else { p.icon_muted }));
    if active { button.fill(p.pressed) } else { button }
}
