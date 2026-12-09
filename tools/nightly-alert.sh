#!/usr/bin/env bash
# The nightly CI alert (ADR-113).
#
# Run by the `nightly alert` job of `.github/workflows/ci.yml` after every
# scheduled run, and after a manual run that asks for it (the `alert` input).
# It looks at both nightlies: this run of CI, and the latest finished scheduled
# run of `crash.yml` (03:41 UTC, on its own). If either failed, it opens the one
# issue labelled `nightly-ci`, or comments on it when it is already open, naming
# each failed job and linking its run. If both are green and the issue is open,
# it closes it.
#
# Why crash.yml is read from here instead of alerting on its own: it is also a
# reusable workflow that ci.yml calls on every push, and GitHub refuses to start
# a workflow whose nested job asks for more permission than its caller holds.
# This repository's default token is read-only, so an `issues: write` job inside
# crash.yml would stop CI on every push.
#
# Needs: gh; GH_TOKEN with `issues: write` and `actions: read`; GH_REPO
# (owner/name); RUN_ID (this run). Optional: ASSIGNEE (who is notified),
# GITHUB_SHA, VERSION. NIGHTLY_ALERT_DRY_RUN=1 reads everything, prints what it
# would write, and writes nothing.
set -euo pipefail

: "${GH_REPO:?GH_REPO is required (owner/name)}"
: "${RUN_ID:?RUN_ID is required}"

LABEL=nightly-ci
TITLE="Nightly CI is failing"
SERVER=${GITHUB_SERVER_URL:-https://github.com}
ASSIGNEE=${ASSIGNEE:-}
DRY=${NIGHTLY_ALERT_DRY_RUN:-}

write() {
    if [ -n "$DRY" ]; then
        printf 'dry run, would run:'
        printf ' %q' "$@"
        printf '\n'
    else
        "$@"
    fi
}

# The jobs of a run that did not succeed, one name per line. A job still running
# (this one) has no conclusion yet and is not listed; a skipped job is not a
# failure.
failed_jobs() {
    gh api "repos/$GH_REPO/actions/runs/$1/jobs?per_page=100" --paginate \
        --jq '.jobs[] | select(.conclusion == "failure" or .conclusion == "timed_out" or .conclusion == "cancelled") | .name'
}

bullets() {
    local name
    while IFS= read -r name; do
        # The backticks are Markdown, not a command substitution.
        # shellcheck disable=SC2016
        [ -n "$name" ] && printf -- '- `%s`\n' "$name"
    done
    return 0
}

today=$(date -u +%Y-%m-%d)
ci_url="$SERVER/$GH_REPO/actions/runs/$RUN_ID"
ci_failed=$(failed_jobs "$RUN_ID")

# The crash nightly: the latest scheduled run on master that has finished.
crash=$(gh run list -R "$GH_REPO" --workflow crash.yml --event schedule \
    --branch master --status completed --limit 1 \
    --json databaseId,conclusion,url,createdAt \
    --jq '.[0] // empty | "\(.databaseId) \(.conclusion) \(.url) \(.createdAt)"')
crash_failed=""
crash_line="no finished scheduled run found"
if [ -n "$crash" ]; then
    read -r crash_id crash_conclusion crash_url crash_at <<<"$crash"
    crash_line="[$crash_at]($crash_url), $crash_conclusion"
    if [ "$crash_conclusion" != success ]; then
        crash_failed=$(failed_jobs "$crash_id")
        # A run can fail with no failed job (a workflow that did not start).
        [ -n "$crash_failed" ] || crash_failed="(the run failed: $crash_conclusion)"
    fi
fi

issue=$(gh issue list -R "$GH_REPO" --label "$LABEL" --state open --limit 1 \
    --json number --jq '.[0].number // empty')

echo "CI run $RUN_ID failed jobs: ${ci_failed:-none}"
echo "crash-save-loop: $crash_line; failed jobs: ${crash_failed:-none}"
echo "open alert issue: ${issue:-none}"

if [ -z "$ci_failed" ] && [ -z "$crash_failed" ]; then
    if [ -n "$issue" ]; then
        write gh issue comment "$issue" -R "$GH_REPO" --body "**$today: both nightlies are green again.** CI: $ci_url. crash-save-loop: $crash_line. Closed by the \`nightly alert\` job (ADR-113)."
        write gh issue close "$issue" -R "$GH_REPO"
    fi
    exit 0
fi

body="**$today: a nightly run failed.**"
body+=$'\n\n'"CI, run $ci_url"
[ -n "${GITHUB_SHA:-}" ] && body+=" (commit \`${GITHUB_SHA:0:7}\`${VERSION:+, version $VERSION})"
body+=$'\n'
if [ -n "$ci_failed" ]; then
    body+=$'failed:\n'"$(bullets <<<"$ci_failed")"$'\n'
else
    body+=$'green.\n'
fi
body+=$'\n'"crash-save-loop, latest scheduled run: $crash_line"$'\n'
if [ -n "$crash_failed" ]; then
    body+=$'failed:\n'"$(bullets <<<"$crash_failed")"$'\n'
fi
body+=$'\n'"This issue is opened, commented and closed by the \`nightly alert\` job of \`ci.yml\` (ADR-113). It closes itself after a night on which both are green."

if [ -n "$issue" ]; then
    write gh issue comment "$issue" -R "$GH_REPO" --body "$body"
    exit 0
fi

# The label is created on first use, so the repository needs no setup by hand.
write gh label create "$LABEL" -R "$GH_REPO" --color B60205 \
    --description "A scheduled CI run failed (ADR-113)" 2>/dev/null || true
args=(gh issue create -R "$GH_REPO" --title "$TITLE" --label "$LABEL" --body "$body")
[ -n "$ASSIGNEE" ] && args+=(--assignee "$ASSIGNEE")
write "${args[@]}"
