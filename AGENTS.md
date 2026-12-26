## fedblog

fedblog is a federated blog application and a participating application of Presence Engine (`sematula/presence-engine`). seanmatula.com is its first deployment; deployment config and local composition live in the parent repository, `sematula/dev-seanmatula.com`, which includes this repository as a submodule. Nothing seanmatula-specific or deployment-specific belongs here, and fedblog must never depend on Presence's database or internals; it consumes authorized content over ActivityPub. Read `docs/architecture-direction.md` and `docs/representation-and-projection.md` before changing storage, editing, or ActivityPub exchange.

Issues, research, ADRs, and the glossary live in this repository. Project skills for this workspace live in the parent `.agents/skills/` tree.

## Agent skills

### Issue tracker

Issues live as GitHub issues on `sematula/fedblog`. Pass `-R sematula/fedblog` to `gh`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: a root `GLOSSARY.md` and `docs/adr/` for fedblog, created when the first term or decision needs one. Presence Engine's glossary is in `presence/` and is not this repo's. See `docs/agents/domain.md`.

### Semantic architecture

When this repository is opened on its own, load the parent skill that matches the change: `../.agents/skills/semantic-modeling`, `activitypub-conformance`, `application-boundary-review`, `representation-and-projection`, or `semantic-authorization`. Skip them for routine work with no semantic, federation, persistence-boundary, representation, or authorization consequence. Presence principles live in the Presence repository.

### Research

Research notes go in `docs/research/`, one Markdown file per question, citing primary sources.

### Release maturity

fedblog is alpha. Load the parent skill `../.agents/skills/release-maturity` before changing version numbers, tags, GitHub Releases, changelogs, README maturity text, `SECURITY.md` supported versions, or crates.io publish flags, and before judging whether fedblog is ready to leave alpha, beta, or RC. Policy: `../docs/release-maturity.md`.

### Commits

Commit and push here first. The parent repository then records the new submodule commit in its own commit.

<!-- postman-note-start -->
## Postman

This repository keeps its API work as Postman files under `postman/`: specs, collections, environments, flows and mocks, beside the code, reviewable in Git and runnable in CI. Build on them instead of ad-hoc requests or one-off scripts, so tests, mocks and docs stay reusable and nobody redoes the work next session.

For API work, look at the project first, then load the `postman:` skill that fits before writing code. `postman:api-engineer` is the entry point when no narrower one fits. Pure questions and one-line edits don't need one. If another workflow skill (planning, TDD, debugging) also applies, load it first, then the Postman skill.
<!-- postman-note-end -->
