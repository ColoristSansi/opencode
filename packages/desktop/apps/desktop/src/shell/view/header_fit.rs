//! How far the session header gives way so its title fits (`session/header/fit-machine.ts`): the
//! worktree's name hides first, then the project's name, then the actions drop their details
//! (`compact`); only then does the title truncate. A plain state machine fed the widths the
//! header's pieces had at the last layout, returning the same state when nothing changes.

use std::cell::Cell;

/// The fit, as Desktop's `HeaderFitState`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum HeaderFit {
    Full,
    WorktreeHidden,
    ProjectHidden,
    Compact {
        /// The actions' expanded width on entry, until their compact width is measured.
        expanded: Option<f32>,
        /// The width compacting freed: expanding takes it back.
        saved: f32,
    },
}

/// What one layout measured (`HeaderFitMeasuredEvent`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Measured {
    pub location: f32,
    pub title_box: f32,
    /// What the title section's content needs, the title at its full width.
    pub title: f32,
    /// The project's name and the gap before it.
    pub project: f32,
    /// The worktree's name and the gap before it, if it shows one.
    pub worktree: Option<f32>,
    /// The location's widest (60% of the header beside a subagent's ancestors).
    pub limit: f32,
    pub actions: f32,
}

impl HeaderFit {
    /// 0 shows the whole location, 1 hides the worktree's name, 2 the project's too.
    pub(crate) fn collapse(self) -> u8 {
        match self {
            Self::Full => 0,
            Self::WorktreeHidden => 1,
            _ => 2,
        }
    }

    /// The title doesn't fit even with the location collapsed: the actions show without details.
    pub(crate) fn compact(self) -> bool {
        matches!(self, Self::Compact { .. })
    }

    /// `compact.settled`: the actions were measured after they drew compact.
    pub(crate) fn settled(self, actions: f32) -> Self {
        match self {
            Self::Compact { expanded: Some(e), .. } => Self::Compact { expanded: None, saved: (e - actions).max(0.0) },
            other => other,
        }
    }

    /// `measured`: hidden labels keep their own width, so a fit never depends on an earlier one.
    pub(crate) fn measured(self, m: Measured) -> Self {
        let collapse = self.collapse();
        let worktree = m.worktree.unwrap_or(0.0);
        let expanded = m.location + if collapse >= 1 { worktree } else { 0.0 } + if collapse >= 2 { m.project } else { 0.0 };
        let saved = match self {
            Self::Compact { expanded: None, saved } => saved,
            Self::Compact { expanded: Some(e), .. } => (e - m.actions).max(0.0),
            _ => 0.0,
        };
        // Everything past the location and title is the actions', fitted against their expanded
        // width: compact actions expand again once the title fits beside them.
        let available = m.location + m.title_box - m.title - saved;
        if expanded.min(m.limit) <= available {
            return Self::Full;
        }
        if m.worktree.is_some() && (expanded - worktree).min(m.limit) <= available {
            return Self::WorktreeHidden;
        }
        if (expanded - worktree - m.project).min(m.limit) <= available {
            return Self::ProjectHidden;
        }
        match self {
            Self::Compact { .. } => Self::Compact { expanded: None, saved },
            _ => Self::Compact { expanded: Some(m.actions), saved: 0.0 },
        }
    }
}

const FIT_KEPT: usize = 16;

/// One session's settled header fit and measured widths in [`FitLru`].
#[derive(Clone, Copy)]
pub(super) struct FitEntry {
    pub(super) key: u64,
    pub(super) actions_ctx: u64,
    pub(super) widths_key: u64,
    pub(super) title_w: f32,
    pub(super) project_w: f32,
    pub(super) worktree_w: Option<f32>,
    pub(super) fit: HeaderFit,
    pub(super) info_stamp_deps: u64,
    pub(super) info_hash: u64,
}

impl FitEntry {
    pub(super) const EMPTY: Self = Self {
        key: 0,
        actions_ctx: 0,
        widths_key: 0,
        title_w: 0.0,
        project_w: 0.0,
        worktree_w: None,
        fit: HeaderFit::Full,
        info_stamp_deps: 0,
        info_hash: 0,
    };
}

/// Per-window bounded inline LRU of settled session header fits (`createSessionHeaderFit`).
#[derive(Clone, Copy)]
pub(crate) struct FitLru {
    entries: [FitEntry; FIT_KEPT],
    len: u8,
}

impl Default for FitLru {
    fn default() -> Self { Self::new() }
}

impl FitLru {
    const fn new() -> Self {
        Self { entries: [FitEntry::EMPTY; FIT_KEPT], len: 0 }
    }

    pub(super) fn key_of(server: &str, id: &str) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        (server, id).hash(&mut h);
        h.finish().max(1)
    }

    pub(super) fn find(&self, key: u64) -> Option<FitEntry> {
        let slice = &self.entries[..usize::from(self.len)];
        slice.iter().rev().find(|e| e.key == key).copied()
    }

    pub(super) fn upsert(&mut self, entry: FitEntry) {
        let len = usize::from(self.len);
        if let Some(pos) = self.entries[..len].iter().position(|e| e.key == entry.key) {
            self.entries[pos] = entry;
            if pos + 1 < len {
                self.entries[pos..len].rotate_left(1);
            }
            return;
        }
        if len < FIT_KEPT {
            self.entries[len] = entry;
            self.len += 1;
        } else {
            self.entries.copy_within(1.., 0);
            self.entries[FIT_KEPT - 1] = entry;
        }
    }
}

/// The per-window header fit cache registered in `kernel::build` (keeps `struct App` field count flat).
pub(crate) static HEADER_FIT: opencode_kernel::Slot<Cell<FitLru>> = opencode_kernel::Slot::new();
