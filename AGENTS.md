## fedblog

fedblog is a federated blog application and an independent consumer of Presence Engine (`sematula/presence`). seanmatula.com is its first deployment; deployment config and local composition live in the parent repository, `sematula/dev-seanmatula.com`, which includes this repository as a submodule. Nothing seanmatula-specific or deployment-specific belongs here, and fedblog must never depend on Presence's database or internals; it consumes authorized content over ActivityPub.

Everything about fedblog lives in this repository: issues, research, ADRs, glossary and agent config.

## Agent skills

### Issue tracker

Issues live as GitHub issues on `sematula/fedblog`. Pass `-R sematula/fedblog` to `gh`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: a root `GLOSSARY.md` and `docs/adr/` for fedblog, created when the first term or decision needs one. Presence Engine's glossary is in `presence/` and is not this repo's. See `docs/agents/domain.md`.

### Research

Research notes go in `docs/research/`, one Markdown file per question, citing primary sources.

### Commits

Commit and push here first. The parent repository then records the new submodule commit in its own commit.
