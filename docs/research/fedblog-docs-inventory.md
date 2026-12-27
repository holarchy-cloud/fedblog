# fedblog docs inventory against current skill standards

Bounded reading of fedblog agent-facing docs on `main` at `d26f685` (27 December 2026), against writing-for-agents, domain-modeling format, and the shared rewrite rules on the parent map. This note does not rewrite any artifact.

Ticket: [fedblog #10](https://github.com/sematula/fedblog/issues/10). Map: [fedblog #9](https://github.com/sematula/fedblog/issues/9). Shared rules: [parent #21](https://github.com/sematula/dev-seanmatula.com/issues/21) Notes.

Standards used:

- writing-for-agents: parent `.agents/skills/writing-for-agents/SKILL.md`
- glossary format: parent `.agents/skills/domain-modeling/GLOSSARY-FORMAT.md`
- ADR format and three-part bar: parent `.agents/skills/domain-modeling/ADR-FORMAT.md` and `SKILL.md`
- Shared rewrite rules, copied from parent #21 and restated on fedblog #9:
  - ADRs: re-judge every ADR against the three-part bar. Keepers get the current template. Failures and superseded decisions are deleted. A changed decision gets a new ADR that names the old approach under Considered Options.
  - Glossary: format pass plus real gaps only. Bold other glossary terms inside definitions, strip implementation leakage, add a term only when a rewrite finds a real gap. Settled terms stay unless a doc contradicts them.
  - Architecture notes: rewrite only where they fail writing-for-agents as agent-consumed docs, or where they contradict glossary or ADRs. `docs/agents/` layout stays closed; touch those files only for stale commands or writing-for-agents failures.

Environment checked: `gh` 2.108.0 (2026-12-16). Documented flags `--parent`, `--blocked-by`, `--add-sub-issue`, `--add-blocked-by`, and JSON fields `blockedBy` / `issue_dependencies_summary` all work on this `gh`.

## Summary of gaps

| Artifact | Verdict | Rewrite trigger |
| --- | --- | --- |
| `AGENTS.md` | Gaps | writing-for-agents: weak pointers, stale "created when", parent-relative paths, missing skill branches |
| `docs/agents/issue-tracker.md` | Commands current | No stale `gh` commands. Layout stays closed |
| `docs/agents/domain.md` | Template leftovers | writing-for-agents sediment: multi-context and `src/` layout this repo does not have |
| `docs/agents/triage-labels.md` | Labels match tracker | No stale labels. Human "Edit the column" line is a no-op for agents |
| `GLOSSARY.md` | Format pass needed | Missing bold cross-references; behaviour and protocol leakage; candidate real gaps Article, Note, write-back |
| `docs/adr/0001-…` | Keeper | Current template: drop YAML front matter. Three-part bar holds |
| `docs/adr/0002-…` | Keeper, weaker surprise | Current template: drop YAML front matter. LICENSE already states the grant |
| `docs/architecture-direction.md` | Rewrite | writing-for-agents failures and stale current-behaviour wording |
| `docs/representation-and-projection.md` | Light rewrite | Duplicates ADR 0001; editor-slice cache; weak Presence pointer |

No ADR is superseded. No architecture note contradicts a settled glossary definition or an ADR decision. Architecture notes do contradict current code on "authoring XML is not current behaviour".

## `AGENTS.md` against writing-for-agents

Always-loaded file: `AGENTS.md` (43 lines). Last touched in `084acd4`.

### Pointers

writing-for-agents: a context pointer states what the material is and lists the branches that should trigger reaching it. Front-load the leading word. One trigger per branch.

| Pointer | What it names | Branches it lists | Gap |
| --- | --- | --- | --- |
| Line 3 | `docs/architecture-direction.md` and `docs/representation-and-projection.md` | "before changing storage, editing, or ActivityPub exchange" | Two targets, three branches, no split of which note handles which branch. Presence `AGENTS.md` line 3 does split: architecture-direction first, then the focused note that matches the change |
| Line 3 | Presence principles | none | "live in the Presence repository" with no path and no branch |
| Lines 11, 15, 19 | `docs/agents/*` | issue work, triage, domain docs | Adequate. Each names the file and the skill area |
| Line 19 | `GLOSSARY.md`, `docs/adr/` | none beyond "domain docs" | Says they are "created when the first term or decision needs one". Both already exist (`GLOSSARY.md`; `docs/adr/0001-…`, `docs/adr/0002-…`) |
| Line 19 | Presence glossary | none | Path `presence/` assumes the parent checkout. Standalone clone has no `presence/` |
| Line 23 | parent semantic skills | "semantic, federation, persistence-boundary, representation, or authorization consequence" | Skill names listed; parent `AGENTS.md` lines 44–48 list a distinct branch per skill. Path prefix `../.agents/skills/` appears only on the first name. fedblog has no `.agents/` tree of its own |
| Line 31 | `../.agents/skills/release-maturity`, `../docs/release-maturity.md` | version, tag, release, changelog, README maturity, `SECURITY.md`, crates.io, leaving alpha/beta/RC | Branches are listed. Paths are parent-relative. `release-maturity/SKILL.md` line 10 documents the submodule case; a standalone clone cannot follow `../` |
| Lines 37–42 | Postman files and `postman:` skills | API work | Generic plugin note. `postman:` skills are not in the parent `.agents/skills/` tree |

Missing pointers the map itself requires: writing-for-agents before editing `AGENTS.md` or any agent-read doc; domain-modeling before editing `GLOSSARY.md` or ADRs (fedblog #9 Notes). `AGENTS.md` never names those skills.

### Other writing-for-agents failures

- **Identity restated.** Opening paragraph restates glossary intro, README lines 5–6, and parent `AGENTS.md` lines 6–8. writing-for-agents: cut identity the body already carries; keep each meaning in a single source of truth.
- **Negation as steering.** "Nothing seanmatula-specific or deployment-specific belongs here, and fedblog must never depend on Presence's database or internals" (line 3). "Skip them for routine work…" (line 23). writing-for-agents: prompt the positive; a prohibition earns its place only as a hard guardrail, paired with the target behaviour. The ActivityPub-only participation rule is a real guardrail; the sentence still leads with the ban.
- **Parent-checkout assumption.** "When this repository is opened on its own" (line 23) then points at `../.agents/skills/…`. Those paths exist only when fedblog sits beside the parent tree. Standalone open cannot load them.
- **Cache of triage labels.** Line 15 lists the five labels that `docs/agents/triage-labels.md` already maps.
- **No completion criteria.** The file is mostly pointers, which is the right ladder. The architecture pointer still fails the branch test above.

What already holds: issue-tracker `-R sematula/fedblog`; research location `docs/research/`; commit-here-first; Postman directory named.

## `docs/agents/*`

Layout stays closed. Inventory only stale commands and writing-for-agents failures. Last `docs/agents` commit: `d26f685`.

### `docs/agents/issue-tracker.md`

Compared with parent `.agents/skills/setup-matt-pocock-skills/issue-tracker-github.md` and live `gh` 2.108.0.

- Create / read / list / comment / label / close commands match the template and current `gh help`.
- Sub-issue and blocking commands match `gh` 2.94+ flags that 2.108 still exposes (`gh issue create --help`, `gh issue edit --help`).
- `gh issue view 10 -R sematula/fedblog --json blockedBy` returns `{"nodes":[],"totalCount":0}`, so the documented jq `[.blockedBy.nodes[] | select(.state == "OPEN")]` is valid.
- `gh api repos/sematula/fedblog/issues/10 --jq .issue_dependencies_summary.blocked_by` returns `0`.
- Frontier query hard-codes `repos/sematula/fedblog/issues/<map>/sub_issues` (line 55). That is this repo, not a stale slug.
- Always-pass `-R sematula/fedblog` is the submodule gotcha the template's "infer from git remote" line would miss. Keep.

No stale command found. The "Older `gh`" API fallbacks are unused on 2.108 and still correct as fallbacks.

writing-for-agents: the file restates `gh --help`. The setup template requires that cache, and `--help` does not encode this repo's `-R` rule or wayfinder operations. Not a rewrite trigger under the closed-layout rule.

### `docs/agents/domain.md`

Matches parent `.agents/skills/setup-matt-pocock-skills/domain.md`, plus a Presence Engine section (lines 13–15).

writing-for-agents sediment for this single-context repo:

- `GLOSSARY-MAP.md` and `src/<context>/docs/adr/` (lines 8–9, 29–43). fedblog has neither `GLOSSARY-MAP.md` nor `src/`. Workspace members are `crates/api` and `crates/editor` (`Cargo.toml`).
- `/grill-with-docs` and `/improve-codebase-architecture` (line 11) are skill names, not files in this repo.

The Presence Engine section is live: Presence glossary and ADRs live in the Presence repo (`presence/GLOSSARY.md`, `presence/docs/adr/`). Path `presence` again assumes the parent checkout.

`GLOSSARY.md` and `docs/adr/` exist, so "proceed silently" if missing is currently idle, not false.

Layout stays closed. These leftovers are writing-for-agents relevance failures if the rewrite ticket chooses to touch the file; they are not stale commands.

### `docs/agents/triage-labels.md`

Five canonical roles map to labels that exist on `sematula/fedblog` (`gh label list -R sematula/fedblog`): `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. Tracker strings match the skill strings.

Wayfinder labels (`wayfinder:map`, `wayfinder:research`, and siblings) exist on the tracker and are not triage roles. The file does not need to list them.

Line 15, "Edit the Label in our tracker column…", is a human setup instruction. writing-for-agents: a line that never bears on the agent's task is a no-op for the agent. Not a stale label.

## `GLOSSARY.md` against GLOSSARY-FORMAT.md

File: `GLOSSARY.md`. Last commit `fd6a5dc`. Single-context root glossary; no `GLOSSARY-MAP.md`. Structure matches the format: `# fedblog`, one-paragraph context, `## Language`, term / definition / `_Avoid_`.

### Format pass

GLOSSARY-FORMAT.md: "Bold other glossary terms inside a definition." Current definitions:

| Term | Other glossary terms used unbolded | Source |
| --- | --- | --- |
| Intro | participating application, instance, Application | `GLOSSARY.md` line 3 |
| Instance | Application | line 8: "hosts the deployment's Application actor" |
| Participating application | Application | line 12: "hosts an Application actor" |
| Application | Instance | line 16: "hosted by a fedblog instance" |
| Projection | none of the four terms | line 20 |

"Define what it IS, not what it does" and "one or two sentences":

- **Instance** second sentence, "It tracks other instances so inboxes and outboxes can interact", is behaviour, and inbox/outbox are protocol surfaces (`crates/api/src/lib.rs` lines 82–86).
- **Application** second sentence, "It has its own inbox and outbox, and it receives content from a followed actor", is behaviour. Presence `GLOSSARY.md` lines 43–45 defines Application as a publication container without inbox/outbox.
- **Participating application** second sentence names fedblog as an example. Acceptable as identity; "hosts an Application actor" is behaviour.
- Intro "stores them locally" is implementation.

Implementation leakage (domain-modeling `SKILL.md` line 68: glossary "totally devoid of implementation details"):

- Inbox, outbox, followed actor, "stores them locally".
- ActivityPub `Application` in the Application definition is the domain identity, not leakage.

Settled terms stay unless a doc contradicts them. No inventoried architecture note or ADR redefines Instance, Participating application, Application, or Projection. Presence Projection (`presence/GLOSSARY.md` lines 67–69) is broader ("particular consumer, purpose, or environment"); fedblog's wording is the local settled term.

`_Avoid_` lists are present and opinionated.

### Real gaps

Shared rule: add a term only when a rewrite finds a real gap. Architecture notes and `AGENTS.md` already use these undefined words:

| Candidate | Where used | Gap? |
| --- | --- | --- |
| **Article** | `GLOSSARY.md` line 3; ADR 0001; both architecture notes; `crates/api/src/lib.rs` lines 336, 367–372 | Real gap. fedblog stores an ingested Article as a DocBook `article`. Presence defines Article (`presence/GLOSSARY.md` lines 47–49). Agents in this repo are told Presence's glossary is not this repo's (`AGENTS.md` line 19) |
| **Note** | same docs; `note_to_xml` at `crates/api/src/lib.rs` lines 360–364 | Real gap, same reason. Presence defines Note (`presence/GLOSSARY.md` lines 51–53). fedblog stores a `<note>` document, not a DocBook article |
| **write-back** | `docs/architecture-direction.md` lines 7, 23; `docs/representation-and-projection.md` line 27 | Real gap. The architecture notes treat write-back as a named later objective with an authorization limit. No glossary term |
| Follow / followed actor | `GLOSSARY.md` line 16; README line 32 | ActivityPub activity. Not a fedblog-specific concept unless a rewrite finds agents overloading it |
| DocBook, BaseX, PSP, Axonn | ADR 0001; architecture notes | Implementation or research. Glossary format: general or implementation names do not belong |
| Owner | Presence `GLOSSARY.md` lines 63–65; architecture-direction line 23 "does not grant fedblog authority" | Presence-owned. A fedblog rewrite should not copy it unless fedblog docs start using Owner as a local term |

Do not add BaseX, DocBook, or Yugabyte. representation-and-projection.md line 9 mentions Presence's Yugabyte database; that is Presence implementation.

## Every `docs/adr/*`

Two files. Neither is superseded. Code still stores ingested objects as XML in BaseX keyed by ActivityPub object id (`crates/api/src/lib.rs` lines 330–364, 439–443; `crates/api/tests/ingest.rs`). License in tree is BUSL-1.1 (`LICENSE` lines 1–16; `crates/api/Cargo.toml` line 5).

Current template (`ADR-FORMAT.md` lines 9–15): title plus 1–3 sentences. No YAML front matter. Optional Considered Options and Consequences only when they add value. Numbering `0001-slug.md`.

### ADR 0001 — ingested objects stored as XML keyed by ActivityPub id

File: `docs/adr/0001-ingested-objects-stored-as-xml-keyed-by-activitypub-id.md`. Commit `fd6a5dc`.

**Format.** YAML `status: accepted` (lines 1–3) is not in the current template. Body is one paragraph: context, decision, and why storage is distinct from representation. Fits "an ADR can be a single paragraph". No Considered Options. The rejected JSON-as-store alternative is implied, not recorded.

**Three-part bar.**

1. Hard to reverse: yes. Store shape, DocBook vs note XML, and keying by object `id` (`lib.rs` `store_ingested` / `object_resource`).
2. Surprising without context: yes. A reader of ActivityPub JSON ingest would expect JSON or HTML storage, not BaseX XML.
3. Real trade-off: yes. XML store vs keeping ActivityStreams JSON; DocBook `article` vs a note schema still open; key by object `id` vs activity `id`.

Qualifies as architectural shape and as a technology choice with lock-in (BaseX). **Keeper.** Rewrite: drop front matter; keep the paragraph; add Considered Options only if the rewrite wants the JSON-store alternative remembered.

Still accurate: "the note schema can be settled later" (`note_to_xml` is a small `<note><content>` document). "ActivityPub exchange stays JSON with HTML `content`" matches ingest reading `content` HTML (`html_to_docbook_paras`, lines 375+). "A later raw or XML exchange option is mid-term" matches architecture-direction line 21.

### ADR 0002 — Business Source License 1.1

File: `docs/adr/0002-business-source-license.md`. Commit `187c49a`.

**Format.** Same YAML `status: accepted`. Body is one paragraph covering license, grant, change date, and Presence remaining AGPL-3.0. Matches `LICENSE` parameters and README License section.

**Three-part bar.**

1. Hard to reverse: yes. License change is legal, not a code edit.
2. Surprising without context: weaker. `LICENSE` and README already state Licensor, Additional Use Grant, Change Date 2030-12-26, and Apache-2.0. The surprising remainder is why fedblog is BUSL while Presence stays AGPL-3.0 and the two talk over ActivityPub (ADR 0002 last sentence).
3. Real trade-off: yes. BUSL vs AGPL vs Apache; README and LICENSE record the choice.

Qualifies as a constraint and as a boundary decision (Presence AGPL vs fedblog BUSL). **Keeper**, with surprise mostly carried by `LICENSE`. Rewrite: drop front matter; keep the Presence-license split, which `LICENSE` does not state.

No other ADR files. Next number would be `0003`. No changed decision that would require a new ADR naming an old approach.

## Architecture notes

`AGENTS.md` line 3 tells agents to read both notes before changing storage, editing, or ActivityPub exchange. Shared rule: rewrite only where they fail writing-for-agents as agent-consumed docs, or where they contradict glossary or ADRs.

### `docs/architecture-direction.md`

Last commit `fd6a5dc`. 27 lines.

**Against glossary and ADRs.** Role as participating application, Application actor, BaseX as application store, XML storage, JSON+HTML exchange, and "never reads Presence tables" agree with `GLOSSARY.md`, ADR 0001, and `AGENTS.md` line 3. No glossary contradiction. No ADR contradiction.

**Against current code (relevance, writing-for-agents).**

- Line 7: "Authoring XML and writing back to Presence are later proving-ground objectives, not current behavior." Local XML authoring is current: README lines 9, 40–44; `GET`/`PUT /api/pages/hello` (`lib.rs` line 81); `parse_article` / `write_article` (`crates/editor/src/document.rs`). Write-back is still not current. The sentence joins a live editor slice to a later objective.
- Line 9: "fedblog may host its own Application actor." README line 7 and actor routes (`lib.rs` lines 82–83) show that it does host one.

**writing-for-agents failures.**

- Line 3 tells the reader to "Distinguish decisions, design objectives, and research questions." The note never labels those buckets. `docs/representation-and-projection.md` does (Decisions / Current representations / Design objectives / Research questions). The instruction is a no-op until the structure exists.
- Line 3 pointer: "Presence principles, persistence boundaries, authorization, and the Presence Engine profile live in the Presence repository." No paths. Presence keeps those at `presence/docs/architecture-direction.md`, `persistence.md`, `authorization.md`, `interop-profile.md` (`presence/AGENTS.md` line 3).
- Lines 17–21 restate ADR 0001 (XML in BaseX, HTML `content`, later raw/XML). Duplication of the ADR.
- Negation: "never reads Presence tables" (line 13), "not current behavior" (line 7), "not a Presence-hosted integration actor" (line 9), "not Presence requirements" (line 27). The Presence-hosted distinction is a real guardrail (`presence/docs/interop-profile.md` line 27); the others can be stated as the current positive rule.
- PSP/Axonn paragraph (lines 25–27) is research sediment relative to an agent changing storage or exchange. README line 48 already points at `docs/research/psp-page-schema.md`.

The note is short, so sprawl is not the failure. The failures are pointer wording, missing hierarchy the note itself demands, duplication of ADR 0001, and stale current-behaviour lines.

### `docs/representation-and-projection.md`

Last commit `fd6a5dc`. 27 lines.

**Against glossary and ADRs.** Line 6 cites ADR 0001 and matches it. Line 7 matches ADR 0001's JSON+HTML exchange. Line 8 matches architecture-direction's BaseX choice. Projection language matches glossary **Projection**. No glossary or ADR contradiction.

**Against current code.** Lines 13–15 match `document.rs`: Article tab is title, sections, plain paragraphs; unexpected attributes and children error (lines 26, 57); Raw tab is documented in README line 30. Still current.

**writing-for-agents failures.**

- Line 3: "Presence architecture for shared projections lives in the Presence repository." No path. Presence note is `presence/docs/representation-and-projection.md`.
- Lines 5–8 restate ADR 0001 and the BaseX decision already in architecture-direction. The ADR citation is the right pointer; the restated decision is a second copy.
- Lines 13–15 cache the live editor slice that README Progress also holds. writing-for-agents: a document that restates a lookup the environment or README already confesses is a cache. This cache is the part most likely to go stale.
- Line 21 "Keep `psp:rid` and `psp:tid` only as local research findings" is a research pointer, not a representation rule. README line 48 already names the research file.

The Decisions / Current / Objectives / Research split is the hierarchy architecture-direction lacks. Rewrite, if ticket #15 chooses one, can keep that split, point at ADR 0001 instead of restating it, and drop or refresh the editor-slice cache.

## Out of inventory, noted only as evidence

`docs/research/architecture-handoff-assessment.md` line 21 still says fedblog "does not record the accepted Follow." Code and tests now record it (`lib.rs` `record_accepted_follow` lines 302–317; `crates/api/tests/follow.rs` `inbox_accept_records_the_followed_application`; README line 32). Research notes were not in this ticket's rewrite set. The architecture notes under inventory do not repeat that stale Follow claim.

## What this inventory does not decide

Tickets #12–#15 decide the rewrites. This note records gaps only. `docs/agents/` layout stays closed. No artifact on `main` was edited.
