//! Flat shell right column (Windows wide side-tab windows): square, edge-to-edge, no elevation.

use opencode_ui::palette::{Elevate as _, Pal};
use rune::{El, col, el};

/// How far the open side card's elevation shows past the side region's start edge.
pub(super) const SIDE_BLEED: f32 = 4.0;
/// Corner radius of the raised side card and its fade scrim.
pub(super) const CARD_RADIUS: f32 = 10.0;

/// Flat shell look (Windows wide side-tab windows): square, edge-to-edge right column.
pub(super) fn flat() -> bool { opencode_ui::style::flat() }

/// Side card bleed past the column edge: 4 pt upstream, none under the flat shell.
pub(super) fn side_bleed() -> f32 { if flat() { 0.0 } else { SIDE_BLEED } }

/// Side card and clip corner radius: 10 pt upstream, square under the flat shell.
pub(super) fn card_radius() -> f32 { if flat() { 0.0 } else { CARD_RADIUS } }

/// The side column's card surface: raised and rounded upstream; plain and square under the flat shell.
#[inline(never)]
pub(super) fn card_frame(p: &Pal) -> El {
    if flat() {
        return col().w_full().fill(p.bg_base);
    }
    col().w_full().radius(CARD_RADIUS).fill(p.bg_base).elevate(p.raised)
}

/// The 1 pt rule between the main and side columns under the flat shell, running the column's full height.
pub(super) fn side_rule_left(p: &Pal) -> Option<El> {
    flat().then(|| {
        el().key("side-rule-left").pin(Some(0.0), Some(0.0), None, Some(0.0)).w(1.0).fill(p.border).inert().a11y_hidden()
    })
}
