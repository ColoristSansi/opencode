# Upstream sync

How this fork follows upstream `anomalyco/opencode` and decides what happens to its local customizations.

## Fork model

- `origin` is `ColoristSansi/opencode` (this fork). `upstream` is `anomalyco/opencode` (read-only reference). Never push to `upstream`.
- `custom` is the only working branch. The **custom commits** are the commits reachable from `custom` but not from `upstream/dev`; each one is a **local customization**. Every custom commit message must say why the fork needs it, so a later sync can judge whether it is still needed.
- `dev` (local) and `origin/dev` mirror `upstream/dev` with fast-forwards only. They are never a base for work.
- This fork ignores the upstream branch guidance in `AGENTS.md` (base on `origin/dev`, target PRs at `dev`): base `custom` on `upstream/dev`, commit to `custom`, and diff against `upstream/dev`.

## Read-only check

Before starting work in a session, or whenever asked, check whether upstream has moved without changing branches or files:

```sh
git fetch upstream dev --quiet
git rev-list --count custom..upstream/dev
```

A non-zero count means upstream has new commits. Report one line (for example, "upstream/dev has N new commits; ask to sync upstream") and continue the user's task. Do not rebase, merge, or push unless the user asks to sync.

## Sync

Run this only when the user asks to follow or sync upstream ("同步上游", "跟随上游更新").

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

Read each custom commit's diff and message, and the upstream diff. Note which custom commits touch files or concepts that the upstream updates changed.

### 3. Verdict for each custom commit

Give every custom commit exactly one verdict:

- **Keep**: the upstream updates leave the customization's intent and content valid on the new upstream base, and the rebase applies it unchanged (upstream may still touch unrelated parts of a shared file, such as `AGENTS.md`).
- **Adapt**: upstream changed the same area or structure the customization relies on, so it must be reapplied or rewritten for the new upstream base while preserving its original intent.
- **Drop**: upstream now includes equivalent content, or the customization's premise no longer exists (for example, upstream shipped the feature or rewrote the document the fork was patching).

**Keep** is the default and needs no confirmation. Ask the user before any **Drop**, and before any **Adapt** that would materially change the customization's intent or scope. Anything that cannot be classified is an exception; stop and ask.

Ask with the environment's decision prompt (Claude Code: the `AskUserQuestion` popup; elsewhere: numbered options with a recommendation). Do this before starting the rebase when the verdicts are already clear, or as soon as a conflict reveals them.

### 4. Rebase

Rebase `custom` onto the latest `upstream/dev`, dropping the commits marked **Drop** and resolving **Adapt** conflicts in the rebase:

```sh
git rebase upstream/dev custom
```

Do not create merge commits. Do not push anything until the rebase finishes and verification passes.

### 5. Verify

- `git rev-list --count custom..upstream/dev` is `0`.
- `git log --oneline upstream/dev..custom` lists only the kept or adapted custom commits, each with its intent intact.
- The kept and adapted changes are present in the files (`git diff --stat upstream/dev..custom`).
- No conflict markers or leftover rebase state, and `git status` is clean.
- If a customization touches code, run the checks that area needs (see `AGENTS.md`); documentation-only changes need no build.

### 6. Push `custom` and refresh the `dev` mirror

```sh
git push --force-with-lease origin custom
```

Then fast-forward `dev` and `origin/dev` to `upstream/dev`. Both must already be ancestors of `upstream/dev`; otherwise treat it as an exception.

```sh
git branch -f dev upstream/dev
git push origin dev
```

### 7. Report

Report in Chinese: the upstream range synced, the verdict and reason for each custom commit, what changed on `custom` and `dev`, and the resulting `origin/custom` commit.

## Exceptions

Stop, explain which step is blocked, and ask the user with a decision popup (retry, skip, or abort). Never stash, reset, `--force` (beyond the `--force-with-lease` above), or discard changes on your own. This covers at least:

- The working tree is dirty, or the current branch is not `custom`.
- A custom commit cannot be given a verdict, or an **Adapt** materially changes its intent or scope.
- `git push --force-with-lease` is rejected.
- `dev` or `origin/dev` is not an ancestor of `upstream/dev` and cannot be fast-forwarded.

## Glossary

- **Upstream update**: commits on `upstream/dev` that are not yet in `custom`.
- **Custom commit**: a commit on `custom` not reachable from `upstream/dev`; one local customization per commit.
- **Keep / Adapt / Drop**: the three sync verdicts for a custom commit — reapply unchanged, reapply on the new structure preserving intent, or remove because upstream now covers it.
