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

sha=$(gh pr view "$pr" --json headRefOid --jq .headRefOid)
runs() { gh run list --commit "$sha" --json databaseId,status,conclusion,workflowName --jq "$1"; }
sizes() { gh api "repos/$GH_REPO/actions/runs/$1/artifacts" --jq '.artifacts[] | "  \(.name)  \(.size_in_bytes / 1e6 * 100 | round / 100) MB"'; }

# A push needs a moment before its runs exist.
for _ in {1..12}; do
  [[ $(runs length) != 0 ]] && break
  sleep 10
done
[[ $(runs length) != 0 ]] || { echo "no workflow run for $sha" >&2; exit 1; }
while [[ $(runs 'map(select(.status != "completed")) | length') != 0 ]]; do sleep 20; done

echo "commit $sha"
# gh pr checks exits 0 on a cancelled check. Only the newest run of each workflow counts.
unfinished=$(runs 'group_by(.workflowName) | map(.[0] | select(.conclusion != "success")) | length')
if ! gh pr checks "$pr" || [[ $unfinished != 0 ]]; then
  runs '.[] | select(.conclusion != "success") | "\(.databaseId) \(.workflowName): \(.conclusion)"' | while read -r id result; do
    echo "--- run $id $result"
    # Without the cleanup after the failed step, and without step name and time on each line.
    gh run view "$id" --log-failed |
      sed -E '/Post job cleanup\./,/Cleaning up orphan processes/d; s/\t[^\t]*\t[^ ]+ /: /' | tail -n 60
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
    echo "main at ${main#* }:"
    sizes "${main% *}"
  else
    echo "no successful Build run on main to compare with. Start one, wait until it completes, then run this script again:"
    echo "  gh workflow run build.yml -R $GH_REPO --ref main"
  fi
else
  echo "no Build run for this commit: setup size unknown"
fi
