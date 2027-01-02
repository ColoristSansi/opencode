//! The titlebar row (`titlebar.tsx`): Desktop's `titlebar-v2` header across the window's top.
//! Top tabs put the app menu (off macOS), Search sessions, Automations, Settings, the tab strip and `+` in it;
//! side tabs and the inbox, on Windows, only the app menu and the sidebar toggle. Its gaps, the
//! bands above and below the controls and the stretch after `+` move the window, double-click
//! to maximize it and, on Windows, right-click for the window menu.

use rune_kit::shell::{TabOrientation, TabOverflow, WindowTitlebar};

pub(super) mod band;

use super::*;
use crate::layout_state::TabLayout;
use opencode_i18n::t;

/// The tab strip's key, whose width at the last layout the tabs share.
const STRIP: &str = "tab-strip";

/// Floor step (pt) for overflowing strip widths so most 1 pt resize ticks relayout without rebuilding.
const STRIP_BUCKET_PT: f32 = 8.0;

/// The width Desktop keeps for the traffic lights before top tabs (`macTrafficLightsBaseWidth`).
const LIGHTS_W: f32 = 74.0;

/// Matched-flight ids for the controls that move between the titlebar and the sidebar.
pub(crate) const NAV_HOME: &str = "shell-nav-home";
pub(crate) const NAV_SEARCH: &str = "shell-nav-search";
pub(crate) const NAV_NEW: &str = "shell-nav-new";
pub(crate) const NAV_AUTOMATIONS: &str = "shell-nav-automations";

/// Memoized narrow titlebar tabs trigger while the tabs drawer is closed, keyed on active tab
/// identity/title/status/avatar, Home state, visible tab count, palette, readability, scale, touch, and locale.
fn narrow_tabs_trigger(s: &App, p: &Pal) -> El {
    use crate::narrow::NarrowHost as _;
    use std::hash::{DefaultHasher, Hash, Hasher};

    if s.narrow_state().tabs.is_open() {
        return crate::narrow::tabs::trigger(s, p);
    }
    let _ = &*s.appearance_state.icons;
    let current = s.current_tab();
    let home = current.is_none() && s.home_shown();
    let count = s.tab_count();
    let mut h = DefaultHasher::new();
    (
        (p.theme, p.generation, p.dark, p.forced, p.readable, opencode_ui::readability::stamp()),
        opencode_i18n::locale().id(),
        opencode_ui::scroller::device_scale().to_bits(),
        opencode_ui::style::touch_controls(),
        (
            rune::Tracked::id(&s.appearance_state.icons),
            rune::Tracked::version(&s.appearance_state.icons),
        ),
        count,
        current.as_deref(),
        home,
    )
        .hash(&mut h);
    if let Some(t) = current.as_deref().and_then(|uid| s.tab(uid)) {
        let face = super::tab_strip::face(s, t);
        let status = if t.is_draft() { s.tab_status(&t.id) } else { s.tab_status_of(t) };
        (
            t.is_draft(),
            face.title.as_str(),
            status,
            face.dir,
            face.project.map(|pr| {
                (
                    pr.id.as_str(),
                    pr.name.as_str(),
                    pr.directory.as_str(),
                    pr.icon.url.as_str(),
                    pr.icon.override_url.as_str(),
                    pr.icon.color.as_str(),
                )
            }),
        )
            .hash(&mut h);
    }
    rune::memo("narrow-tabs-trigger", h.finish(), || crate::narrow::tabs::trigger(s, p))
}

/// Whether the routed session's identity header lives in the window titlebar instead of the 48pt
/// overlay over the timeline: Windows, the side-tab (Sidebar) layout, a wide window, the session
/// page itself, and a left-to-right interface. Every other page and layout (Home, settings, drafts,
/// the connection screen, narrow windows, top tabs, macOS/Linux, RTL) keeps the header it had.
pub(crate) fn session_in_titlebar(s: &App) -> bool {
    if !cfg!(target_os = "windows") || opencode_i18n::direction() != opencode_i18n::Direction::Ltr {
        return false;
    }
    // Untracked: callers pass the stamp into their cache inputs (`titlebar_band`) and read this
    // outside subscriptions (`shell`, `session_body`), so no raw route/transcript churn leaks out.
    let _paused = rune::tracked::Paused::new();
    if !(s.tab_layout() == TabLayout::Vertical && !s.narrow() && !s.settings_open()) {
        return false;
    }
    let route = rune::Tracked::untracked(&s.route);
    let Route::Session { id, .. } = &*route else { return false };
    crate::session_state::view(s, id) == crate::session_state::View::Session
}

/// `(route session id, displayed transcript target, loading)` of the session whose header the
/// titlebar hosts, or `None` when [`session_in_titlebar`] is false.
pub(crate) fn titlebar_session_subject(s: &App) -> Option<(&str, &str, bool)> {
    if !session_in_titlebar(s) {
        return None;
    }
    let _paused = rune::tracked::Paused::new();
    let route = rune::Tracked::untracked(&s.route);
    let Route::Session { id, .. } = &*route else { return None };
    let displayed = s.displayed_session(id);
    let loading = s.loading_session(id);
    Some((id.as_str(), displayed.unwrap_or(id), loading))
}

/// The titlebar row's gap between its leading controls, the growing session slot and trailing
/// controls (explicit so the header padding below and the slot geometry stay in step).
pub(crate) const TITLEBAR_GAP: f32 = 6.0;

/// Points before the caption buttons kept clear at the row's end (matching `WindowTitlebar`'s
/// default, now explicit so the review toggle pinned by `shell` lands on its reserved slot).
pub(crate) const SESSION_TITLEBAR_TRAILING_PAD: f32 = 12.0;

/// The gap between adjacent controls in the session titlebar's trailing cluster (plugin titlebar
/// items, the pinned Split view button and the review toggle slot), matching the header actions.
pub(crate) const SESSION_TITLEBAR_CONTROL_GAP: f32 = 8.0;

/// Right padding of the header row inside the session titlebar: the last header action (Session
/// details) sits `SESSION_TITLEBAR_HEADER_PAD + TITLEBAR_GAP` = [`SESSION_TITLEBAR_CONTROL_GAP`]
/// before the trailing cluster (and the review toggle), matching the header actions' own gaps.
pub(crate) const SESSION_TITLEBAR_HEADER_PAD: f32 = SESSION_TITLEBAR_CONTROL_GAP - TITLEBAR_GAP;

/// Where the session header's slot starts on the Windows side-tab titlebar row: leading padding
/// (`INSET_START - 2`), the 36 pt app menu, a [`TITLEBAR_GAP`], the 28 pt sidebar toggle and
/// another [`TITLEBAR_GAP`].
const SESSION_TITLEBAR_SLOT_X: f32 = (super::sidebar::INSET_START - 2.0) + 36.0 + TITLEBAR_GAP + 28.0 + TITLEBAR_GAP;

/// The session header's indent past [`SESSION_TITLEBAR_SLOT_X`] so its crumbs line up with the
/// main content's left edge. `aside_w` is the sidebar's live aside width (`w + GAP_ROOM`): the
/// panel starts `GAP_ROOM` past it, the shell inset adds 8, and the header text sits 10 in, so
/// the crumbs belong at `aside_w + 10`.
pub(crate) fn session_titlebar_indent(aside_w: f32) -> f32 {
    session_titlebar_indent_raw(aside_w).max(0.0)
}

/// [`session_titlebar_indent`] before clamping at zero. `SidebarLive::header_indent` holds this
/// raw value: it dips negative as a closed sidebar's aside settles to its 8 pt gap room, and
/// `El::live_width` clamps the drawn width at 0. The dock flight writes the aside's animated
/// laid-out width here each frame, so the crumbs follow the panel edge exactly (one layout
/// frame behind the aside's own spring), while drags snap it 1:1.
pub(crate) fn session_titlebar_indent_raw(aside_w: f32) -> f32 {
    aside_w - super::sidebar::GAP_ROOM + 8.0 + 10.0 - SESSION_TITLEBAR_SLOT_X
}

/// The current session header indent, from the sidebar's live aside width (which follows the
/// dock spring and 1:1 drag through `SidebarLive::header_indent`).
pub(crate) fn session_titlebar_indent_now(s: &App) -> f32 {
    let aside_w = s
        .kernel
        .slots
        .try_untracked(&super::sidebar::SIDEBAR_LIVE)
        .map(|lv| lv.aside_w.get())
        .filter(|w| w.is_finite() && *w > 0.0)
        .unwrap_or_else(|| s.sidebar_shown_w() + super::sidebar::GAP_ROOM);
    session_titlebar_indent(aside_w)
}

/// The review toggle at the titlebar's far right, immediately left of the caption buttons, for
/// the Windows side-tab session titlebar. While the open side strip owns the toggle
/// (`toggle_in_strip`) the strip draws it, so the titlebar leaves its slot empty.
fn session_titlebar_toggle_slot(s: &App) -> Option<El> {
    if crate::panels::view::toggle_in_strip(s) {
        return None;
    }
    Some(el().key("titlebar-toggle-slot").size(28.0, 28.0).shrink_by(0.0))
}

/// The titlebar header indent for a main-content left edge at `main_x` (raw, may go negative when
/// clamped): the crumbs sit 8 (panel inset) + 10 (header inset) points in.
pub(crate) fn session_titlebar_indent_for_main_x(main_x: f32) -> f32 {
    main_x + 8.0 + 10.0 - SESSION_TITLEBAR_SLOT_X
}

/// Keeps `SidebarLive::header_indent` on the main panel's laid-out left edge across live frames
/// (sidebar drag and dock flight), where no view runs; rest snaps keep it exact otherwise. The
/// live width lands one layout frame behind the moving panel and `El::live_width` clamps at 0.
pub(crate) fn track_main_content_left(main_content: El) -> El {
    main_content.on_layout_tx(|s: &mut App, r: [f32; 4], tx: &mut Tx| {
        if opencode_i18n::direction() != opencode_i18n::Direction::Ltr {
            return;
        }
        let lv = s.kernel.slots.untracked(&super::sidebar::SIDEBAR_LIVE);
        if lv.header_indent.set(session_titlebar_indent_for_main_x(r[0])) {
            tx.live_only();
        }
    })
}

/// Where the floating review toggle anchors: at the titlebar's far right (centred in the row,
/// [`SESSION_TITLEBAR_TRAILING_PAD`] before the caption buttons) for the Windows side-tab session
/// titlebar when `anchored`, else its header/strip anchor. Returns `(top, right, paint origin)`.
pub(crate) fn side_toggle_anchor(anchored: bool, toggle_top: f32, toggle_right: f32, main_top: f32) -> (f32, f32, [f32; 2]) {
    if anchored {
        let ch = chrome();
        (((ch.row_h - 28.0) / 2.0).max(0.0), ch.caption_w + SESSION_TITLEBAR_TRAILING_PAD, [0.0, 0.0])
    } else {
        (toggle_top, toggle_right, [0.0, main_top])
    }
}

/// The row, where this layout and platform keep one.
pub(super) fn titlebar(s: &App, p: &Pal, cx: &mut Cx<App>) -> Option<El> {
    let chrome = chrome();
    if chrome.row_h == 0.0 {
        return None;
    }
    let insets = cx.chrome_insets();
    let top = chrome.layout == TabLayout::Horizontal;
    let bar = WindowTitlebar::from_insets(insets)
        .key("titlebar")
        .height(chrome.row_h)
        .top_padding(chrome.row_pad)
        .leading_padding(leading_pad(top, chrome.caption_row, insets.leading, s.effective_zoom_for(cx.system_text_scale())))
        .trailing_padding(SESSION_TITLEBAR_TRAILING_PAD)
        .gap(TITLEBAR_GAP)
        .fill(p.bg_deep)
        // Right to left the row runs from the caption buttons, which stay on the right
        // (`titlebar.tsx:192`), as the traffic lights stay on the left.
        .direction(ui_direction());
    // Desktop's app menu is Windows' and Linux's (`windows-menu.tsx`); a browser has none.
    #[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
    let bar = bar.leading(crate::app_menu::button(s, p).motion(GLIDE));
    // A narrow window's row holds one trigger for the tabs' drawer, `px-2` (`titlebar.tsx:755`),
    // and the titlebar items' row 6 after it (`gap-1.5`).
    if chrome.narrow {
        let items = crate::plugin_host::titlebar_items(s, p);
        let trigger = narrow_tabs_trigger(s, p);
        let mut built = bar.trailing_padding(if items.is_some() { 8.0 } else { 8.0 + 6.0 }).tabs(trigger);
        if let Some(items) = items {
            built = built.trailing(items);
        }
        // Along the foot, its controls sit in the row's top 36, 8 clear of the window's edge.
        if chrome.bottom {
            let row = built
                .key("titlebar-foot")
                .height(chrome.row_h - 8.0)
                .top_padding(0.0)
                .build(&crate::palette::kit(p))
                .window_drag_thresholded();
            return Some(col().key("titlebar").w_full().h(chrome.row_h).child(row));
        }
        return Some(built.build(&crate::palette::kit(p)).role("group").window_drag_thresholded());
    }
    if !top {
        // Stationary titlebar toggle swaps immediately (`packages/app/src/shell/titlebar/titlebar.tsx:810`).
        let open = *s.sidebar_open;
        let toggle = if open {
            // When the sidebar is open, `toggle_button` draws no unread badge and never depends on
            // the routed session; memoizing it pauses tracked reads so `toggle_button`'s
            // `current_tab()` never poisons `"titlebar"` with `&*s.route` on Side Tabs / Inbox switches.
            let toggle_ver = (
                (p.theme, p.generation, p.dark, p.forced, p.readable, opencode_ui::readability::stamp()),
                opencode_i18n::locale().id(),
                crate::keymap::overrides::version(),
            );
            rune::memo("sidebar-toggle", toggle_ver, || toggle_button(s, p, true, false))
        } else {
            toggle_button(s, p, false, false)
        };
        let mut built = bar.leading(toggle);
        if session_in_titlebar(s) {
            // The session identity header occupies the growing middle slot between the leading
            // controls and the trailing cluster; its crumbs are indented to the main panel's edge.
            let items = crate::plugin_host::titlebar_items(s, p);
            let toggle_slot = session_titlebar_toggle_slot(s);
            if let Some(split) = crate::shell::focus_mode::layout_buttons::split_view_button(s, p) {
                // Experimental › Full panel pins Split view left of the review toggle; the cluster
                // keeps the header's 8 pt spacing between plugin items, Split view and the toggle.
                let mut parts = Vec::with_capacity(3);
                if let Some(items) = items { parts.push(items); }
                parts.push(split);
                if let Some(slot) = toggle_slot { parts.push(slot); }
                built = built.trailing(row().key("session-titlebar-trailing").gap(SESSION_TITLEBAR_CONTROL_GAP).center_y().children(parts));
            } else {
                // Without Full panel the trailing children stay direct so the titlebar is
                // pixel-identical to the pre-experiment layout (row gap between items and slot).
                if let Some(items) = items { built = built.trailing(items); }
                if let Some(slot) = toggle_slot { built = built.trailing(slot); }
            }
            let indent = session_titlebar_indent_now(s);
            if let Some(header) = super::session::titlebar_header(s, p, indent) {
                built = built.tabs(header);
            }
            return Some(built.build(&crate::palette::kit(p)).role("group").window_drag_thresholded());
        }
        if let Some(items) = crate::plugin_host::titlebar_items(s, p) {
            let items = match ui_direction() {
                rune::Direction::Rtl => items.ml(12.0),
                _ => items.mr(12.0),
            };
            built = built.trailing(items);
        }
        return Some(built.build(&crate::palette::kit(p)).role("group").window_drag_thresholded());
    }
    // `-me-0.5`: the first tab's avatar 10 from Search, past the row's gap and the tab's own inset (#63108).
    let settings_open = s.settings_open();
    let route = rune::Tracked::untracked(&s.route);
    let home_open = *route == Route::Home && *s.gestures.home_open && !settings_open;
    let auto_open = *route == Route::Automations && !settings_open;
    let nav_ver = (
        (p.theme, p.generation, p.dark, p.forced, p.readable, opencode_ui::readability::stamp()),
        opencode_i18n::locale().id(),
        crate::keymap::overrides::version(),
        home_open,
        auto_open,
        s.search_label(),
    );
    let nav = rune::memo("titlebar-nav", nav_ver, || {
        row()
            .gap(2.0)
            .mr(-2.0)
            .center_y()
            .no_window_drag()
            .child(home_button(p, home_open))
            .child(search_button(p, s.search_label()))
            .child(automations_button(p, auto_open))
    });
    let pinned_bar = super::sidebar::pinned_area::horizontal(s, p);
    let (visible_indices, sections) = crate::shell::navigation::tabs::horizontal_strip_indices(s);
    // Floor-quantize overflowing strip widths to 8 pt steps so the budget never exceeds the
    // real width (or crowds `+` / trailing controls) and most resize ticks stay relayout-only;
    // reject negative widths, and keep width 0 as `Some(0.0)` so tabs shrink instead of jumping to full width.
    // A divider takes its point and one more gap of the row.
    let fits = full_strip_w(visible_indices.len()) + sections.breaks.len() as f32 * 7.0;
    let viewport = cx.layout_with(STRIP, move |r| {
        let w = r[2];
        (w.is_finite() && w >= 0.0 && w < fits).then(|| if w >= STRIP_BUCKET_PT { (w / STRIP_BUCKET_PT).floor() * STRIP_BUCKET_PT } else { 0.0 })
    }).flatten();
    let strip = super::tab_strip::tab_strip_filtered(s, p, STRIP, TabOrientation::Horizontal, viewport, Some(new_button(p)), &visible_indices, sections);
    let bar = bar.leading(nav);
    let mut bar = match pinned_bar {
        Some(pins) => bar.leading(pins.no_window_drag()),
        None => bar,
    };
    if let Some(items) = crate::plugin_host::titlebar_items(s, p) {
        let items = match ui_direction() {
            rune::Direction::Rtl => items.ml(12.0),
            _ => items.mr(12.0),
        };
        bar = bar.trailing(items);
    }
    Some(bar.tabs(strip).build(&crate::palette::kit(p)).role("group").window_drag_thresholded())
}

/// Points before the row's first control: `ps-3.5` on Windows, `ps-[sidebar-inset - 2]` beside
/// side tabs (so the menu's glyph lines up with the sidebar's icons), past the traffic lights'
/// 74pt and `pl-2.5` on macOS, and `px-2` elsewhere and in full screen. Linux's row under Rune's
/// own frame (`caption_row`) is Windows'.
fn leading_pad(top: bool, caption_row: bool, lights: f32, zoom: f32) -> f32 {
    match () {
        _ if caption_row && top => 14.0,
        _ if caption_row => INSET_START - 2.0,
        // `WindowTitlebar` already keeps the lights' own width clear; `lights` is in the
        // view's points, the lights' 74 in the window's.
        _ if lights > 0.0 => (LIGHTS_W / zoom - lights).max(0.0) + 10.0,
        _ => 8.0,
    }
}

/// A titlebar icon button (`IconButton` ghost-muted large, `!w-9`): 36 × 28, the hover wash,
/// a press brightening the icon to base ink, and the pressed wash with base ink while `pressed`.
fn nav_button(p: &Pal, key: &str, label: &str, glyph: &'static Icon, pressed: bool) -> El {
    let b = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .size(36.0, 28.0)
        .radius(6.0)
        .focus_inset(p)
        .center()
        .hover(if pressed { rune::Color::TRANSPARENT } else { p.hover })
        // `ghost-muted`'s `:active` brightens the icon to `icon-base`; its pressed wash loses to the
        // hover rule, whose `:not([data-expanded])` makes it the more specific, so the hover wash stays.
        .press_color(p.icon)
        .child(icon(glyph, 16.0).color(if pressed { p.icon } else { p.icon_muted }));
    if pressed { b.fill(p.pressed) } else { b }
}

fn automations_button(p: &Pal, open: bool) -> El {
    nav_button(p, "automations", t!("automations.title"), &crate::automations::CLOCK, open)
        .help(t!("automations.title"))
        .matched(NAV_AUTOMATIONS).matched_crop().motion(GLIDE)
        .on_press(|s: &mut App, tx: &mut Tx| crate::automations::toggle(s, tx))
}

fn home_button(p: &Pal, open: bool) -> El {
    let label = t!("home.title");
    nav_button(p, "home", label, &super::sidebar::pinned_area::SESSIONS_STACK, open)
        .help(label).help_keys(crate::keymap::Bind::Home.keycaps())
        .matched(NAV_HOME).matched_crop().motion(GLIDE)
        .on_press(|s: &mut App, tx: &mut Tx| {
            s.toggle_home(tx);
        })
}

fn search_button(p: &Pal, label: &'static str) -> El {
    nav_button(p, "search", label, &ic::MAGNIFYING_GLASS, false)
        .help(label).help_keys(crate::keymap::Bind::SessionSearch.keycaps())
        .matched(NAV_SEARCH).matched_crop().motion(GLIDE)
        .on_press(|s: &mut App, tx: &mut Tx| {
            s.close_settings();
            s.open_session_search(tx)
        })
}

/// `+` after the last tab (`RecentlyClosedTabsMenu`'s trigger, 28 × 28): a new session tab, and
/// on a right-click the Recently closed menu.
fn new_button(p: &Pal) -> El {
    row()
        .key("new")
        .role("button")
        .label_static(t!("command.session.new"))
        .size(28.0, 28.0)
        .radius(6.0)
        .focus_inset(p)
        .center()
        .hover(p.hover)
        // As `nav_button`: pressed, the icon brightens and the hover wash stays.
        .press_color(p.icon)
        .help(t!("command.session.new")).help_keys(crate::keymap::Bind::TabNew.keycaps())
        .matched(NAV_NEW).matched_crop().motion(GLIDE)
        .preserve_focus_on_press(true)
        .on_press(|s: &mut App, tx: &mut Tx| s.new_session(tx))
        .on_secondary_press(|s: &mut App, press: rune::PointerPress, tx: &mut Tx| crate::recently_closed::open(s, press, tx))
        .child(icon(&ic::PLUS, 16.0).color(p.icon_muted))
}

/// A width at which `tabs` titlebar tabs, the gaps between them and the + after them all fit
/// at their full width: from there up the strip's width changes nothing the view draws. It
/// errs wide (every tab unpinned, a generous gap and +), which only reads the width sooner.
fn full_strip_w(tabs: usize) -> f32 {
    let TabOverflow::ShrinkThenScroll { max_width, .. } = TabOverflow::HORIZONTAL_DEFAULT else { return f32::INFINITY };
    tabs as f32 * (max_width + 8.0) + 96.0
}
