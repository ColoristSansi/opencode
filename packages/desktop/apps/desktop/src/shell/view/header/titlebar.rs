//! The routed session's identity header and its titlebar-cache stamp for the Windows side-tab
//! titlebar row (`titlebar.rs`). Split from `header.rs` so both stay under the 800-line cap.

use std::hash::{Hash, Hasher};

use opencode_kit::model::{SessionInfo, Transcript};
use rune::El;

use crate::palette::Pal;
use crate::App;

use super::plugins;
use super::{header_info_hash, header_region, header_resizing, launching};

/// The routed session's identity header for the Windows side-tab titlebar row: the same crumbs,
/// title and actions as the overlay header, `indent` points in from the titlebar's leading
/// controls so the crumbs line up with the main content's left edge.
pub(crate) fn titlebar_header(
    s: &App,
    p: &Pal,
    info: Option<&SessionInfo>,
    t: Option<&Transcript>,
    toggle_in_strip: bool,
    precomputed_ctx: plugins::ContextSnapshot,
    titlebar_indent: f32,
) -> El {
    header_region(s, p, info, t, toggle_in_strip, false, Some(precomputed_ctx), Some(titlebar_indent))
}

/// Hash of the non-`Tracked` inputs the routed session header keys on, for `titlebar_band`'s
/// cached region while the header lives in the titlebar row. Reads only untracked state (paused),
/// so the enclosing shell build takes no subscriptions from it.
pub(crate) fn titlebar_stamp(s: &App, p: &Pal) -> u64 {
    let _paused = rune::tracked::Paused::new();
    let Some((id, target, loading)) = super::super::titlebar::titlebar_session_subject(s) else { return 0 };
    let saved = s
        .session_untracked(target)
        .is_none()
        .then(|| super::super::session::saved_header_session(s, target))
        .flatten();
    let info = s.session_untracked(target).or(saved.as_ref());
    let t = rune::Tracked::untracked(&s.transcripts).get(target).filter(|_| !loading);
    let ctx_snap = info.map(|i| plugins::context_snapshot(s, &i.id, t));
    let launch = info.is_some_and(|i| launching(s, i));
    let resizing = header_resizing(s);
    let toggle_in_strip = crate::panels::view::toggle_in_strip(s) && !crate::panels::hold_header_side_slot(s);
    let c = super::super::chrome::chrome();
    let mut h = std::hash::DefaultHasher::new();
    (
        (p.theme, p.generation, p.dark),
        opencode_i18n::locale().id(),
        rune::text::font_epoch(),
        (c.sidebar_header(), c.lights_end.to_bits(), c.layout, c.narrow),
        (session_view::style::touch_controls(), session_view::style::settled_software(), launch, resizing, toggle_in_strip),
        (s.settings.full_panel(), crate::shell::focus_mode::current_layout(s) as u8),
        id,
        target,
        loading,
        info.map(|i| header_info_hash(s, i)),
        ctx_snap.map(|snap| snap.stamp),
        (
            plugins::version(s),
            crate::plugin_host::header_surfaces_version(s),
            crate::plugin_host::ui::tooltip::slot_version_any(s, &["slot:session.header:"]),
            opencode_kit::model::project_sandboxes_version(),
            s.kernel.slots.version(&crate::new_worktree::NEW_WORKTREE),
            crate::servers::runtime::active_server_semantic_stamp(s),
        ),
    )
        .hash(&mut h);
    h.finish().max(1)
}
