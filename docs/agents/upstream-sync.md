# Upstream sync

How this fork follows upstream `anomalyco/opencode` and decides what happens to its local customizations. The decision behind this procedure is recorded in `docs/adr/0001-appearance-only-fork-and-upstream-sync.md`; the canonical Chinese terms are in `GLOSSARY.md` (分叉与上游同步).

## Fork model

- `origin` is `ColoristSansi/opencode` (this fork). `upstream` is `anomalyco/opencode` (read-only reference). Never push to `upstream`.
- `custom` is the only working branch. The **custom commits** are the commits reachable from `custom` but not from `upstream/dev`. They are appearance changes, fork-maintenance docs/config, confirmed build/platform exceptions, and one defer revert per deferred upstream commit. Every custom commit message must say which appearance change it makes (or which maintenance/exception purpose it serves) and why the fork needs it.
- `dev` (local) and `origin/dev` mirror `upstream/dev` with fast-forwards only. They are never a base for work.
- This fork ignores the upstream branch guidance in `AGENTS.md` (base on `origin/dev`, target PRs at `dev`): base `custom` on `upstream/dev`, commit to `custom`, and diff against `upstream/dev`.

## Scope: appearance only

The fork changes only the look of the desktop app (OpenCode Rune).

**Allowed** — files: `packages/desktop/**` and the shared theme/style/icon resources the desktop app consumes directly (`packages/ui/src/theme/`, `packages/ui/src/styles/`, `packages/ui/src/icons/`, `packages/ui/src/assets/icons/`). Content: interface structure, layout, theme colors, component styles, fonts, icons/copy, motion, and the defaults or interaction adjustments those need (for example default navigation, button placement, click behavior).

**Not allowed**: core behavior — data handling, protocol, session and model execution — and every other package (`packages/tui`, the rest of `packages/ui`, `packages/cli`, `packages/server`, `packages/core`, `packages/protocol`, SDKs, …).

Two kinds of non-appearance commit are permitted:

- **Build/platform exception**: product code that is not an appearance change but is needed to build or run the fork on a platform (for example Windows compile fixes). Ask the user with the decision popup before committing it, and add it to the confirmed build/platform exceptions list below.
- **Fork maintenance**: fork-owned docs, ADRs, the glossary, sync reports, the deferred list (`docs/agents/deferred-upstream.md`), and agent/repo configuration. Exempt from the appearance boundary, but document/config-only, with the purpose stated in the commit message.

Self-check before every commit on `custom`: the diff stays inside the allowed appearance locations, or is a confirmed build/platform exception, or is fork maintenance; the commit message says which appearance change it makes and why (or its maintenance/exception purpose); nothing changes core behavior or other packages. When unsure whether a change is appearance or core behavior, stop and ask the user with the decision popup.

### Exceptions list

**Confirmed build/platform exceptions** — agreed with the user after this rule took effect. Empty until the first one:

| Commit | Subject | Why confirmed | Confirmed on |
| --- | --- | --- | --- |
| — | — | None yet | — |

**Existing exceptions (grandfathered)** — these custom commits predate the rule. They are kept as they are and are not retroactive violations:

| Commit | Subject | Why it is listed |
| --- | --- | --- |
| `04a8de1861` | fix(desktop): drop unsized Polled source bounds for Windows | Build/platform: `opencode-p2p` did not compile for the MSVC target |
| `0cf51901d0` | fix(desktop): use official app icon for local channel builds | Existing branding asset for local builds |
| `81f660d1d2` | docs: add agent skills configuration | Fork maintenance |
| `e18ede8585` | docs(agents): add upstream sync rule | Fork maintenance (replaced by this document) |
| `240ac7f598` | docs(ui): add desktop appearance map, glossary and graphify scope | Fork maintenance |

Every rebase rewrites the short SHAs of all custom commits, including the ones in these tables. Step 6 refreshes them; look a commit up by subject when in doubt.

## Read-only check

Before starting work in a session, or whenever asked, check whether upstream has moved without changing branches or files:

```sh
git fetch upstream dev --quiet
git rev-list --count custom..upstream/dev
```

A non-zero count means upstream has new commits. Report one line in Chinese (for example, "上游有 N 条新提交；需要时说「同步上游」") and continue the user's task. Do not rebase, merge, or push unless the user asks to sync.

## Sync

Run this only when the user says 「同步上游」.

### 1. Preflight

Stop and ask the user (see **Exceptions**) unless both of these hold:

- The working tree is clean (`git status --porcelain` is empty).
- The current branch is `custom`.

### 2. Fetch and inventory

```sh
git fetch upstream dev
git fetch origin custom
git log --oneline upstream/dev..custom          # custom commits (local customizations)
git log --oneline custom..upstream/dev          # new upstream commits
git diff --stat "$(git merge-base custom upstream/dev)"..upstream/dev
```

Read each custom commit's diff and message, and every upstream commit's diff and message.

### 3. Classify upstream commits

Give every new upstream commit one class:

- **Conflict**: it has a semantic overlap with any appearance customization, confirmed build/platform exception, or existing exception on `custom` — it touches the same file, the same UI area, or the same function point as one of those, even when git would merge it cleanly. Every entry already in `docs/agents/deferred-upstream.md` is also a conflict and must be offered again.
- **Clean**: it has no such semantic overlap. Clean upstream commits sync directly, without asking.

Fork-maintenance commits (docs/config) do not by themselves make an upstream commit a conflict: upstream edits its own docs freely, and those edits are classified clean. When in doubt, classify as **Conflict**; a conflict only adds a question. A commit that cannot be classified at all is an **exception**: stop and ask.

Classification is a prediction from reading diffs. If the rebase in step 5 conflicts on a commit that was classified clean — in a fork-maintenance file such as `AGENTS.md` or in code — run `git rebase --abort` (`custom` returns to its pre-sync state), reclassify that upstream commit as **Conflict**, add its four-part entry to the report, ask the user with the three-way popup, and restart from step 4 with the updated report. If several such commits surface, handle them together in one report and one popup round.

### 4. Report conflicting items and ask the user

Compose one Chinese report for the sync (format in `docs/agents/upstream-sync-reports/README.md`) and show it in the conversation. Do not write it into the repository yet: it is archived in step 6 once the decisions and the rebase have finished. If the user stops answering or aborts, nothing is written and nothing changes.

Each conflicting upstream commit gets a four-part entry:

1. 上游改了什么、为什么改
2. 和本 fork 的哪项自定义改动相碰（相关自定义提交号与界面区域）
3. 选「同步」后界面/行为会变成什么样
4. 选「暂不同步」的后果

Include the upstream commit id, subject and touched files. Refer to custom commits by subject and their current short SHA; note that the SHA changes after the rebase. Previously deferred entries always appear again, with their deferred date, the last decision, and what has changed since.

Then ask with the decision popup (Claude Code: `AskUserQuestion`; elsewhere: numbered options with a recommendation): one question per conflicting upstream commit, with these options in this order:

1. **同步并保留本 fork 做法** — take the upstream commit and re-apply the related customization on top so the fork's look and intent are preserved.
2. **同步但放弃本 fork 对应做法** — take the upstream commit and drop or trim the customization it supersedes.
3. **暂不同步** — keep the fork's current appearance and behavior, revert the upstream commit on `custom`, and record it in the deferred list.

Ask at most four questions per popup, in upstream order. Collect every decision before touching the branch; if the user stops answering or aborts, change nothing and end the sync.

### 5. Rebase and apply the decisions

```sh
git log --oneline upstream/dev..custom          # save this list: step 6 maps the old SHAs to the new ones
git rebase upstream/dev custom
```

If the rebase conflicts on a commit that step 3 classified clean, abort and reclassify it as described in step 3.

- Clean upstream commits arrive with the new base.
- **同步并保留本 fork 做法**: resolve rebase conflicts by re-applying the related custom commit(s) on the new structure while preserving intent. If preserving intent is impossible or would materially change the customization's scope, stop and ask (exception).
- **同步但放弃本 fork 对应做法**: drop the related custom commit(s), or trim the customization, during the rebase.
- **暂不同步**: after the rebase, revert the upstream commit on `custom` with a commit titled `chore(sync): defer upstream <upstream-short-sha> <subject>`. The body says it is a deferred upstream commit kept out to preserve the fork's appearance and points at `docs/agents/deferred-upstream.md`. For an item that was already deferred, keep its existing defer commit (the rebase carries it) and re-confirm it in the list.
- An item that was deferred before and is now **同步并保留本 fork 做法** or **同步但放弃本 fork 对应做法**: drop the old defer commit during the rebase so the upstream commit takes effect, then apply the chosen handling above. If dropping the old defer commit conflicts with later upstream commits, stop and ask (exception).

Do not create merge commits. Do not push anything until the rebase finishes and verification passes.

### 6. Update the records

1. **Refresh custom SHAs.** The rebase rewrote every custom commit. Map the saved pre-rebase list to `git log --oneline upstream/dev..custom` by subject, and update the short SHAs in both exception tables above and in the 相关自定义提交 / 撤销提交 columns of `docs/agents/deferred-upstream.md`. Add the old→new mapping to the report's decision section.
2. **Deferred list** (`docs/agents/deferred-upstream.md`): add new deferred items, keep re-confirmed ones (update 最近复核日期), remove items that are now taken. The 撤销提交 column holds the post-rebase short SHA of the `chore(sync): defer upstream <upstream-short-sha> <subject>` commit; match defer commits to entries by the upstream short SHA in their title, because upstream SHAs never change.
3. **Archive the report**: save the report with the final decisions, post-rebase SHAs, the old→new mapping and verification results as `docs/agents/upstream-sync-reports/YYYY-MM-DD-<upstream-short-sha>.md`.
4. If the fork's appearance changed (a customization was dropped, trimmed or adapted), update `GLOSSARY.md` and `docs/ui/APPEARANCE-MAP.md` to match.
5. If `packages/desktop` or `packages/ui` appearance code changed, run `graphify update .` from the repo root.
6. Commit the records as fork maintenance: `docs(agents): record upstream sync <YYYY-MM-DD>`.

### 7. Verify

- `git rev-list --count custom..upstream/dev` is `0`.
- `git log --oneline upstream/dev..custom` lists only kept/adapted custom commits, fork-maintenance commits, and one `chore(sync): defer upstream …` commit per deferred entry.
- `docs/agents/deferred-upstream.md` and the defer commits on `custom` match one to one: every entry's upstream short SHA appears in exactly one defer commit title, and every defer commit has an entry.
- Short SHAs in both exception tables and in the deferred list resolve to commits on `custom` (`git cat-file -e <sha>^{commit}`).
- Kept and adapted changes are present in the files (`git diff --stat upstream/dev..custom`); dropped ones are gone.
- No conflict markers or leftover rebase state, and `git status` is clean.
- If desktop code changed, run the checks that area needs (see `AGENTS.md` and `packages/desktop/AGENTS.md`); documentation-only changes need no build.

### 8. Push and refresh the `dev` mirror

```sh
git push --force-with-lease origin custom
```

Then fast-forward `dev` and `origin/dev` to `upstream/dev`. Both must already be ancestors of `upstream/dev`; otherwise treat it as an exception.

```sh
git branch -f dev upstream/dev
git push origin dev
```

### 9. Report

Report in Chinese: the upstream range synced, the clean commits that synced directly, each conflict item's decision and result, deferred items carried forward, what changed on `custom` and `dev`, the resulting `origin/custom` commit, the path of the archived report, and the verification results.

## Exceptions

Stop, explain which step is blocked in Chinese, and ask the user with a decision popup (retry, skip, or abort). Never stash, reset, `--force` (beyond the `--force-with-lease` above), or discard changes on your own. This covers at least:

- The working tree is dirty, or the current branch is not `custom`.
- An upstream commit cannot be classified as clean or conflict from its diff.
- **同步并保留本 fork 做法** cannot preserve the customization's intent without materially changing its scope.
- A defer revert, or dropping an old defer commit, conflicts with later upstream commits.
- `git push --force-with-lease` is rejected.
- `dev` or `origin/dev` is not an ancestor of `upstream/dev` and cannot be fast-forwarded.

A conflict discovered during the rebase is not an exception: abort the rebase and take it back through step 3 and step 4.

## Glossary

- **Upstream update**: a commit on `upstream/dev` not yet in `custom`.
- **Appearance change**: a change to the desktop app's interface, layout, theme, component style, fonts, icons/copy, motion, or the defaults/interaction adjustments those need; no core behavior.
- **Semantic overlap**: an upstream commit touches the same file, UI area, or function point as an appearance change, a confirmed build/platform exception, or an existing exception on `custom`, whether or not git merges it cleanly. Fork-maintenance docs/config edits alone do not count.
- **Conflict**: an upstream update with semantic overlap against an appearance change, a confirmed build/platform exception, or an existing exception, plus every entry in the deferred list; decided by the user.
- **Clean sync**: applying a clean upstream update without asking.
- **Deferred**: the user chose 暂不同步; the upstream commit is reverted on `custom`, recorded in `docs/agents/deferred-upstream.md`, and offered again next sync.

Canonical Chinese terms live in `GLOSSARY.md` under 分叉与上游同步.
