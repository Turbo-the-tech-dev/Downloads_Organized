# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo git merge -C – Precision Merge Commit Control 2026 Edition     ║
# ║ Reuse exact commit message • preserve authorship • elite rebase workflows  ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── Core Purpose of merge -C ───────────────────────────────────────────────
# git merge -C <commit> <branch>
# Creates a merge commit using the EXACT message + authorship + committer info
# from the specified <commit>, but applies it to current HEAD + <branch>

# Key differences from normal merge:
#   git merge foo                  → new merge commit with auto-generated msg
#   git merge -m "custom msg" foo  → new merge commit with your message
#   git merge -C abc123 foo        → new merge commit with abc123's exact message


# ─── Primary Use Case: --rebase-merges + -i workflows ───────────────────────
# Inside interactive rebase with --rebase-merges (-r -i)
# Git generates merge -C lines automatically to preserve original merge messages

# Example todo list fragment during rebase -i -r:
pick  abc1234 Add payment processor
merge -C def4567 Merge branch 'feat/stripe-webhooks'
pick  ghi7890 Add webhook tests
merge -C jkl0123 Merge branch 'feat/subscription-model'

# -C def4567 reuses:
#   • exact commit message from def4567
#   • original author name/email
#   • original committer name/email (if different)
#   • original commit date (author date)

# Result: replayed merge commits look identical to originals (except SHA & parents)


# ─── Manual Usage Outside Rebase (advanced surgery) ─────────────────────────
# Scenario: You want to recreate a merge commit with identical metadata

# 1. Find the merge commit you want to copy
git log --merges --oneline -5
# xyz7890 Merge pull request #42 from dev/payment

# 2. On target branch (e.g. after conflict resolution or transplant)
git merge -C xyz7890 dev/payment

# → creates new merge commit with:
# Subject + body = identical to xyz7890
# Author    = original author of xyz7890
# Date      = original author date
# Committer = you (current user), current time


# ─── Variants & Related Flags ───────────────────────────────────────────────
# merge -c <commit> <branch>
#   Same as -C but opens editor → you can tweak message before finalizing

# merge --no-edit -C <commit>
#   Suppress editor even if merge normally would prompt

# merge --no-ff -C <commit>
#   Force merge commit even if fast-forward possible (rare with -C)

# merge --squash -C <commit>
#   Not compatible – -C only works for real merge commits


# ─── Pro Tips & Safety ──────────────────────────────────────────────────────
# • Only makes sense when <commit> is a real merge commit
#   (git cat-file -t <commit> shows "commit", has 2+ parents)
# • Preserves GPG signatures if original was signed (new commit still needs re-signing)
# • Use with --rebase-merges to maintain clean, traceable history in long-lived branches
# • Visualize result: git log --graph --oneline --decorate --parents

# Elite alias (for manual merge commit replication):
alias gmergec='git merge --no-ff -C'

Beep-bwoop. Zzzt-whirrr dweet-trill!
