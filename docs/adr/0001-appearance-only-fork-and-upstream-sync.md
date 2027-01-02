# Appearance-only desktop fork, user-decided upstream sync

This fork customizes only the look of the desktop app (OpenCode Rune) — interface structure, layout, theme colors, component styles, fonts, icons/copy, motion, and the defaults or interaction adjustments those need; core behavior (data, protocol, session and model execution) stays upstream's, and non-appearance product code is allowed only as a build/platform fix confirmed with the user beforehand. Fork-maintained documentation and configuration are exempt from the appearance boundary and are not conflict sources by themselves; a textual conflict in them during the rebase is re-asked as a conflict. Upstream `anomalyco/opencode` moves fast, so `custom` is rebased onto `upstream/dev` when the user says 「同步上游」: upstream commits with no semantic overlap against a local customization sync directly, while overlapping ones are a **conflict** — reported in Chinese with a four-part explanation and decided by the user one commit at a time (sync and keep the fork's take, sync and drop the fork's take, or defer). A deferred upstream commit is reverted on `custom`, recorded in `docs/agents/deferred-upstream.md`, and offered again at the next sync.

## Considered Options

- **Rebase and sync everything git merges cleanly** — rejected: upstream can change the same file or screen and auto-merge silently, altering the fork's appearance without the user knowing.
- **Treat only git merge conflicts as conflicts** — rejected for the same reason; textual conflicts miss semantic overlap.
- **Classify each local customization as Keep / Adapt / Drop** (the first rule) — rejected: the user chooses about upstream changes, not about our own commits, and a declined upstream change had no defined outcome. This ADR replaces that rule.
- **Abort the whole sync when any conflict is declined** — rejected: unrelated, non-conflicting upstream fixes would be held back.
- **Skip a declined upstream change permanently** — rejected: the user may change their mind, so deferred items are re-offered every sync.
- **Count fork-maintenance docs/config edits as conflict sources** — rejected: upstream edits `AGENTS.md` and other docs often, so every such upstream commit would turn into a question for the user; a textual conflict during the rebase still becomes a conflict.
- **Guard appearance-only automatically with a path script or CI check** — rejected: appearance and logic code share files, so a whitelist would misreport and cost more than the self-check plus commit-message rule.

## Consequences

- `custom` carries the fork's appearance commits, fork-maintenance docs, confirmed build/platform exceptions, and one revert commit per deferred upstream change; `docs/agents/deferred-upstream.md` is the ledger for those reverts.
- Sync asks more questions than a plain rebase; that is the accepted cost of never silently changing the fork's appearance.
- A non-appearance product change is possible only as a build/platform fix confirmed with the user; anything else belongs upstream.
- Every rebase rewrites the short SHAs of custom commits, so the exception tables, the deferred list and reports identify commits by upstream commit id or subject and refresh custom SHAs during each sync.
- The procedure lives in `docs/agents/upstream-sync.md`; canonical Chinese terms are in `GLOSSARY.md` (分叉与上游同步).
