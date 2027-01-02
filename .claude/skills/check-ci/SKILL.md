---
name: check-ci
description: Use when asked to watch or check the CI of a PicPic pull request. Handles waiting for the runs, failure logs, screenshots, setup size and marking the PR ready.
argument-hint: "<PR number>"
---

# Check CI

1. Run from the repo, timeout 40 minutes (a run takes about 7):

   ```bash
   bash .claude/skills/check-ci/check-ci.sh <PR number>
   ```

2. Exit 1 → report the failed check and its cause from the printed log. Leave the PR a draft.
3. "no Build run" and the change affects the exe, DLLs or installer → start one, then repeat step 1. Otherwise skip the size:

   ```bash
   gh workflow run build.yml -R MithunWijayasiri/PicPic --ref <branch>
   ```

4. Look at the screenshots of what the PR changed, dark and light, in `target/ci/<PR number>/`. Not all 28: each one costs tokens. Names: `<theme>-<n>-<state>.png`, such as `dark-8-about.png`.
5. Compare the setup size with main's. Growth the PR does not explain → report it, leave the PR a draft.
6. All good and no work left → `gh pr ready <PR number> -R MithunWijayasiri/PicPic`. Report the sizes and what the screenshots do not show.
