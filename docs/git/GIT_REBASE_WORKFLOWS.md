# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Advanced Rebase Strategies – Elite 2026 Edition                ║
# ║ Precision history surgery • --onto mastery • conflict domination          ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── 1. git rebase --onto : Transplant commit ranges (most powerful) ────────
# Syntax: git rebase --onto <newbase> <oldbase|upstream> [<branch>]
# Goal: Move commits AFTER <oldbase> onto <newbase>

# Classic: Move topic branch from old feature to new base
# Before: topicB branched from topicA which branched from master
git rebase --onto master topicA topicB
# → replays commits after topicA onto master tip

# Remove middle commits (cut range)
git rebase --onto HEAD~5 HEAD~3
# drop commits HEAD~5..HEAD~3

# Port hotfix from release to main
git checkout hotfix-branch
git rebase --onto main release/v1.2 hotfix-branch

# Alias suggestion:
alias gronto='git rebase --onto'
# gronto newbase oldbase [branch]


# ─── 2. Advanced Interactive Rebase Arsenal ─────────────────────────────────
git rebase -i --autosquash origin/main
# auto-squash fixup!/squash! commits

# Commit message conventions for --autosquash magic:
git commit --fixup=HEAD~2       # creates fixup! <msg of HEAD~2>
git commit --fixup :/partial     # by message search
git commit --squash=abc1234      # squash! variant (keeps msg)

# Split one commit into many (edit + reset)
git rebase -i origin/main       # change → edit <bad-commit>
# git rebase stops → now:
git reset HEAD~1                 # unstage the commit, keep changes
git add -p                       # stage pieces → commit #1
git add -p                       # stage next → commit #2
git rebase --continue

# Reorder + combine selectively
# In editor:
# pick    abc123 Core auth logic
# fixup   def456 Forgot null check
# squash  ghi789 Add test coverage
# reword  jkl012 Improve variable names
# drop    mno345 Old debug log

# Exec arbitrary commands mid-rebase
# Useful: lint, test suite, auto-format
# exec npm test || echo "Tests failed - fix before continue"
# exec black . && git add -u


# ─── 3. Rebase Chains + Protected Shared Branches ───────────────────────────
# Strategy: Never rebase shared → use temp branch
git fetch
git checkout -b temp-rebase origin/main
git rebase --onto origin/main origin/feature/old-base feature-branch
# then: git branch -f feature-branch && git push --force-with-lease

# Recover mid-rebase catastrophe
git rebase --abort               # full reset
git rebase --skip                # drop problematic commit
git rebase --edit-todo           # change plan mid-rebase (!)
# or from reflog:
git reset --hard ORIG_HEAD       # before rebase started


# ─── 4. Rebase + Merge Strategies (team level) ──────────────────────────────
# Linear history team (open-source style)
# Dev: rebase origin/main → push --force-with-lease
# Maintainer: merge --ff-only

# Preserve topology + clean (GitLab/Merge trains style)
# Dev: rebase origin/main → push
# CI/Merge queue: final rebase + merge --no-ff

# Avoid rebase hell on long-lived branches
# Use --rebase-merges (preserve merge commits)
git rebase -i --rebase-merges origin/main


# ─── 5. Pro Patterns & Safety Matrix ────────────────────────────────────────
# Pattern           | When                       | Risk     | Safety
# ------------------|----------------------------|----------|-------------------
# Basic rebase      | Private feature            | Low      | --force-with-lease
# --autosquash      | WIP → clean PR             | Low      | Always
# --onto            | Transplant / cut commits   | Medium   | Visualize first
# edit + split      | Atomic commit surgery      | Medium   | reflog backup
# --rebase-merges   | Keep sub-feature merges    | High     | Test heavily
# Never rebase main | Shared / released branches | Extreme  | Forbidden

# Visualize before/after
git log --graph --oneline --decorate --all

Beep-bwoop. Zzzt-whirrr trill-dweet!
