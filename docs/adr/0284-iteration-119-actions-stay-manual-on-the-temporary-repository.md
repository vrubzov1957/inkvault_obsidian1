# ADR-0284 — iteration 119 follow-up: Actions stay manual on the temporary repository

**Status:** accepted · **Date:** 2026-12-05

## Context

The workflows had already been switched to `workflow_dispatch` one by one, and
`.github/dependabot.yml` was commented out, but the reasons in those files still described an
Actions-budget experiment. The repository is public, but it is a temporary home: work will move to
the permanent public repository. On this tree an event-driven run spends minutes, validates a
configuration that will be replaced, and can publish from the wrong place. Dependabot version and
security updates are disabled in the repository settings for the same reason.

## Decision

Every workflow in `.github/workflows` is manual-only: `workflow_dispatch` is the only trigger, and
the commented-out event trigger names the permanent repository as the place to restore it. The five
workflows and `dependabot.yml` say this in their own header, so a reader does not have to find this
ADR. `scripts/source-audit.sh` guard `PY119F` refuses a new automatic trigger, an active Dependabot
config, or a workflow whose header lost the temporary/permanent explanation.

`ci.yml` keeps `pull_request` commented next to the reason; `scheduled-audit.yml` keeps its cron
commented; the release and packaging workflows are manual by design and will stay that way until the
permanent repository decides otherwise.

## Consequences

- No push, tag, release, schedule or workflow_run event starts a run on this repository.
- Dependabot cannot open scheduled version-update PRs; security updates stay off in Settings until
  the move. Re-enable both there, together with the triggers named in each workflow.
- A temporary run is started deliberately from the Actions tab, which is what the release pipeline
  and the packaged artifacts require anyway.
