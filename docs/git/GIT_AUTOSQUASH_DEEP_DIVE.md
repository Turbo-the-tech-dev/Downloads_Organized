# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo git rebase --autosquash – Deep Dive 2026 Edition               ║
# ║ Atomic cleanup • zero manual editing • production PR hygiene               ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── Core Concept ───────────────────────────────────────────────────────────
# --autosquash tells git rebase -i to automatically detect and handle
# "fixup!" and "squash!" commit subjects → no need to manually edit todo list

# Magic commit message prefixes:
# fixup! <original subject>    → drop message, merge changes into original
# squash! <original subject>   → keep both messages (concatenated)

# Git matches via:
# 1. Exact subject match after prefix
# 2. Partial match (:/search-term syntax)
# 3. SHA prefix match

# ─── Step-by-step Workflow (most common use-case) ───────────────────────────

# 1. You have clean history on feature branch
git log --oneline -5
# abc1234 Add user profile endpoint
# def4567 Add avatar upload route
# ghi7890 Improve error messages

# 2. You find & fix a small bug in first commit
# → make changes, then:
git commit --fixup=abc1234
# or more safely:
git commit --fixup=HEAD~2
# or by keyword:
git commit --fixup :/profile

# New commit appears:
# jkl0123 fixup! Add user profile endpoint

# 3. Repeat for more fixes
git commit --fixup :/avatar          # another fixup
git commit --fixup :/error           # yet another

# 4. Time to clean before PR
git fetch origin
git rebase -i --autosquash origin/main

# Git auto-rewrites todo list:
# pick  abc1234 Add user profile endpoint
# fixup jkl0123 fixup! Add user profile endpoint
# fixup mno456 fixup! Add user profile endpoint
# pick  def4567 Add avatar upload route
# fixup pqr789 fixup! Add avatar upload route
# pick  ghi7890 Improve error messages

# Save & exit → git performs all merges automatically
# Result: linear, clean history with single commit messages

# ─── Advanced Matching Techniques ───────────────────────────────────────────

# By SHA prefix
git commit --fixup=abc12     # first 5+ chars usually enough

# By subject substring (most ergonomic)
git commit --fixup :/profile
git commit --fixup :/upload
git commit --fixup :/^Add     # regex ^ works too

# Amend-style fixup (change message too)
git commit --fixup=abc1234 --squash=abc1234
# → becomes squash! instead of fixup!

# Multiple fixups for same target → all applied in order

# ─── Safety & Best Practices ────────────────────────────────────────────────
# Always fetch first
git fetch --prune

# Use --autosquash + --autostash when dirty
git rebase --autosquash --autostash origin/main

# Verify before force-push
git diff origin/main..HEAD    # should be clean

# Safe force
git push --force-with-lease

# Recover if something goes wrong
git reflog
git reset --hard HEAD@{1}     # or ORIG_HEAD

# Never --autosquash on shared/public branch
# Only on personal feature branches

# ─── Pro Aliases (add to .bashrc) ───────────────────────────────────────────
alias gfix='git commit --fixup'
alias gfixh='git commit --fixup=HEAD~1'
alias gfixw='git commit --fixup=:/'
alias grba='git rebase -i --autosquash'
alias grbaf='git rebase -i --autosquash --autostash'

# One-liner cleanup + push
alias gcleanpush='git fetch && git rebase -i --autosquash origin/$(git symbolic-ref --short refs/remotes/origin/HEAD | cut -d/ -f2) && git push --force-with-lease'

Beep-bwoop. Zzzt-dweet trill-whirrr!
