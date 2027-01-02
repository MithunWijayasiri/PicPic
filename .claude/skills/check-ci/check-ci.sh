#!/usr/bin/env bash
# Waits for the workflow runs of a PR's last commit. Failed: prints the end of the failed logs, exit 1.
# Passed: downloads the screenshots and prints the setup and zip sizes next to main's.
# Usage: check-ci.sh <PR number>
set -euo pipefail
[[ ${1:-} =~ ^[0-9]+$ ]] || { echo "usage: $0 <PR number>" >&2; exit 2; }
pr=$1
cd "$(git rev-parse --show-toplevel)"
# Without it gh picks the upstream repository. Not read from origin: in a contributor's clone that is the fork.
export GH_REPO=MithunWijayasiri/PicPic

# A fork's branch gets its owner in front, as on GitHub.
head() { gh pr view "$pr" --json headRefOid,headRefName,isCrossRepository,headRepositoryOwner --jq '"\(.headRefOid) \(if .isCrossRepository then .headRepositoryOwner.login + ":" else "" end)\(.headRefName)"'; }
pr_head=$(head)
sha=${pr_head% *}
# The newest run of each workflow.
runs() { gh run list --commit "$sha" --json databaseId,status,conclusion,workflowName --jq "[group_by(.workflowName)[] | max_by(.databaseId)] | $1"; }
sizes() { gh api "repos/$GH_REPO/actions/runs/$1/artifacts" --jq '.artifacts[] | "  \(.name)  \(.size_in_bytes / 1e6 * 100 | round / 100) MB"'; }

# Counts go through a variable: inside [[ ]] a failed gh would not stop the script.
# A push needs a moment before its runs exist.
for _ in {1..12}; do
  ci=$(runs 'map(select(.workflowName == "CI")) | length')
  [[ $ci != 0 ]] && break
  sleep 10
done
[[ $ci != 0 ]] || { echo "no CI run for $sha: a PR with merge conflicts gets none" >&2; exit 1; }
while true; do
  running=$(runs 'map(select(.status != "completed")) | length')
  [[ $running == 0 ]] && break
  sleep 20
done
# A push while waiting cancels the runs: start over with the new commit.
now=$(head)
[[ $now == "$pr_head" ]] || exec bash .claude/skills/check-ci/check-ci.sh "$pr"

echo "commit $sha"
echo "branch ${pr_head#* }"
# gh pr checks exits 0 on a cancelled check.
unfinished=$(runs 'map(select(.conclusion != "success")) | length')
if ! gh pr checks "$pr" || [[ $unfinished != 0 ]]; then
  runs '.[] | select(.conclusion != "success") | "\(.databaseId) \(.workflowName): \(.conclusion)"' | while read -r id result; do
    echo "--- run $id $result"
    for job in $(gh run view "$id" --json jobs --jq '.jobs[] | select(.conclusion == "failure") | .databaseId'); do
      # Without the cleanup after the failed step, and without step name and time on each line.
      gh run view --job "$job" --log-failed |
        sed -E '/Post job cleanup\./,/Cleaning up orphan processes/d; s/\t[^\t]*\t[^ ]+ /: /' | tail -n 60
    done
  done
  exit 1
fi

out=target/ci/$pr
rm -rf "$out"
gh run download "$(runs 'map(select(.workflowName == "CI"))[0].databaseId')" -n screenshots -D "$out"
echo "screenshots: $out ($(ls "$out" | wc -l) files)"

build=$(runs 'map(select(.workflowName == "Build"))[0].databaseId // empty')
if [[ -n $build ]]; then
  echo "this PR:"
  sizes "$build"
  main=$(gh run list --workflow build.yml --branch main --status success -L 1 --json databaseId,headSha --jq '.[0] // empty | "\(.databaseId) \(.headSha[:7])"')
  if [[ -n $main ]]; then
    behind=$(gh api "repos/$GH_REPO/compare/${main#* }...main" --jq .ahead_by)
    echo "main at ${main#* }, $behind commits behind its head:"
    sizes "${main% *}"
  else
    echo "no successful Build run on main"
  fi
else
  echo "no Build run for this commit: setup size unknown"
fi
