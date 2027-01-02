#!/usr/bin/env bash
# Waits for the workflow runs of a PR's last commit. Failed: prints the end of the failed logs, exit 1.
# Passed: downloads the screenshots and prints the setup and zip sizes next to main's.
# Usage: check-ci.sh <PR number>
set -euo pipefail
[[ ${1:-} =~ ^[0-9]+$ ]] || { echo "usage: $0 <PR number>" >&2; exit 2; }
pr=$1
cd "$(git rev-parse --show-toplevel)"
# Without it gh picks the upstream repository.
GH_REPO=$(git remote get-url origin | sed -E 's#^.*github\.com[:/]##; s#\.git$##')
export GH_REPO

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
if ! gh pr checks "$pr"; then
  for id in $(runs '.[] | select(.conclusion != "success") | .databaseId'); do
    echo "--- run $id"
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
  main=$(gh run list --workflow build.yml --branch main --status success -L 1 --json databaseId,headSha --jq '.[0] | "\(.databaseId) \(.headSha[:7])"')
  echo "main at ${main#* }:"
  sizes "${main% *}"
else
  echo "no Build run for this commit: setup size unknown"
fi
