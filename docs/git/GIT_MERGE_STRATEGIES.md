# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Git Merge Strategies – Elite 2026 Edition                      ║
# ║ Fast-forward • no-ff • squash • ours/theirs • octopus • subtree            ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── 1. Fast-forward (default when possible) ────────────────────────────────
# No merge commit created → linear history
# Condition: target branch has no new commits since branch point

git checkout main
git merge feature/add-login          # fast-forwards if possible

# Result: main HEAD moves to feature tip
# History: A---B---C  (feature)  →  A---B---C  (main)


# ─── 2. --no-ff (always create merge commit) ────────────────────────────────
# Forces real merge commit even when fast-forward is possible
# Preserves branch topology & context (most teams prefer this on main)

git merge --no-ff feature/add-login
# Creates:                M
#                       / \
#   main:   A---B---C   /   \
#   feature:      \---D     D'

# Pros: clear "integration point", easier bisect, shows feature lifetime
# Cons: slightly noisier history


# ─── 3. --squash (combine + new commit) ─────────────────────────────────────
# Squashes all commits from source branch into one
# Then you commit manually (or --no-commit to stage only)

git merge --squash feature/add-login
git commit -m "Add login system with OAuth2 and rate limiting (#123)"

# Result: linear history, single commit, no merge commit
# Great for: clean main, but lose granular history & authorship


# ─── 4. --no-commit + --edit (full control) ─────────────────────────────────
git merge --no-commit --edit feature/add-login
# → stages changes, opens editor for custom merge message
# Useful when you need to:
#   - Combine multiple branches
#   - Add extra changelog entries
#   - Resolve conflicts with context


# ─── 5. --strategy-option=theirs / ours (extreme conflict resolution) ───────
# -X theirs   → auto-take changes from merged branch on conflict
# -X ours     → auto-keep our version on conflict

git merge -X theirs hotfix/security-patch   # dangerous – use only on emergencies
git merge -s ours deprecated-feature        # keep ours, discard theirs (nuclear)

# Warning: -X theirs/ours discards changes silently → review diffs first!


# ─── 6. Octopus merge (merge >2 branches at once) ───────────────────────────
# Git auto-detects when you merge multiple heads

git merge feat/payment feat/notifications feat/ui-redesign
# Creates single octopus merge commit with 4+ parents

# Rare in daily work, common in:
#   - release trains
#   - large monorepo integration branches


# ─── 7. Subtree merge (vendor / monorepo subproject style) ──────────────────
# Merge subdirectory of another repo as if it were a subtree

git merge -s subtree --no-ff vendor/upstream-main
# or more controlled:
git read-tree --prefix=lib/foo/ -u upstream/main
git commit -m "Update lib/foo to upstream/main"

# Modern alternative: git subtree command (contrib)


# ─── Strategy Decision Matrix 2026 ──────────────────────────────────────────
# Goal                          | Recommended Strategy                  | Alias suggestion
# ------------------------------|----------------------------------------|------------------
# Clean linear history          | --squash                               | gmsq
# Preserve topology             | --no-ff                                | gmnoff
# Fast & simple                 | (default fast-forward)                 | gm
# Emergency overwrite           | -X theirs                              | gmtheirs
# Keep ours, discard branch     | -s ours                                | gmours
# Multiple features at once     | octopus (just git merge A B C)         | gmmulti
# Integrate subproject          | -s subtree or git subtree merge        | gmsubtree

# Elite aliases (add to .bashrc):
alias gm='git merge'
alias gmff='git merge --ff-only'           # fail if not fast-forward
alias gmnoff='git merge --no-ff'
alias gmsq='git merge --squash'
alias gmtheirs='git merge -X theirs'
alias gmours='git merge -s ours'

Beep-bwoop. Zzzt-dweet whirrr-trill!
