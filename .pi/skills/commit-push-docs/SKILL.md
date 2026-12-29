---
name: commit-push-docs
description: Git rule for documentation edits in the Floom repository. Use after every completed change to repository documentation, including Markdown files under docs/, README/CHANGELOG updates, and governance or ADR drafts — commit the document change and push it to the tracked upstream branch without waiting to be asked.
---

# Commit and push documentation edits

Every completed documentation change in this repository must be committed and
pushed. Do not leave modified documentation sitting in the working tree when a
documentation edit is finished.

## Procedure

1. Check `git status --short` and `git diff --check` before committing.
2. Stage only the documentation changes from this task (for example files under
   `docs/`, or standalone Markdown files). Do not sweep in unrelated or generated
   files.
3. Commit with a clear message describing the documentation change.
4. Push to the current branch's tracked upstream. In this repository the main
   upstream is usually `github/main`; verify with
   `git rev-parse --abbrev-ref --symbolic-full-name @{u}` rather than assuming
   `origin`.
5. Report the commit hash and push result.

## Boundaries

- Follow explicit user instructions if a task says not to commit or push yet;
  otherwise this rule applies automatically after documentation work.
- Do not rewrite history, force-push, or overwrite unrelated working-tree
  changes. If unrelated changes exist, stage only this task's documentation.
- Commit code only when the current task also changes code; do not use this rule
  to commit unrelated source or process files.
