# fedblog open issues inventory

Inventory of every open issue on `sematula/fedblog` that is not a wayfinder map or ticket, read against the tree at `d26f685` on 27 December 2026. Wayfinder issues `#9`–`#16` are excluded. This note does not relabel, rewrite, or close any issue.

Standards used to judge shape:

- Tracker and labels: `docs/agents/issue-tracker.md`, `docs/agents/triage-labels.md`, parent `.agents/skills/triage/SKILL.md`
- Spec body: parent `.agents/skills/to-spec/SKILL.md`
- Ticket body: parent `.agents/skills/to-tickets/SKILL.md`
- Agent brief: parent `.agents/skills/triage/AGENT-BRIEF.md`

A current triaged issue carries exactly one category role (`bug` or `enhancement`) and one state role (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). A `ready-for-agent` issue is expected to carry an agent brief comment. Specs and tickets published from the current skills receive `ready-for-agent`.

## Scope

Open non-wayfinder issues, from `gh issue list -R sematula/fedblog --state open`:

| Issue | Title | Labels |
| --- | --- | --- |
| [#1](https://github.com/sematula/fedblog/issues/1) | Application inbox ingest to BaseX | `ready-for-agent` |
| [#6](https://github.com/sematula/fedblog/issues/6) | Preserve unrecognized XML in the article editor round trip | none |
| [#8](https://github.com/sematula/fedblog/issues/8) | Ingest only signed delivery from a followed actor | `ready-for-agent` |

Closed children of `#1` used to judge whether that spec is still live: [#2](https://github.com/sematula/fedblog/issues/2), [#3](https://github.com/sematula/fedblog/issues/3), [#4](https://github.com/sematula/fedblog/issues/4), [#5](https://github.com/sematula/fedblog/issues/5). Closed [#7](https://github.com/sematula/fedblog/issues/7) and parent [End-to-end publish to BaseX](https://github.com/sematula/dev-seanmatula.com/issues/19) are cited only where an open issue still names them.

## Summary

| Issue | Labels | Work already done? | Body shape | Current standard missed |
| --- | --- | --- | --- | --- |
| #1 | `ready-for-agent` only | Yes. Spec behaviour is in the tree via closed #2–#5. | Spec | No category label. No agent brief comment. Still open after the work landed. Spec text is stale against the current tree. |
| #6 | none | No. Article-tab parse still rejects unrecognized attributes and markup. | Raw request | Unlabeled. No category or state. Body is neither spec, ticket, nor brief. First acceptance criterion is an unresolved or. Names a source path. |
| #8 | `ready-for-agent` only | No. Unsigned inbox POST still ingests. Follow records are not consulted on Create, Update, or Delete. | Ticket | No category label. No agent brief comment. Blocking prose is stale: named blockers are closed. |

## #1 Application inbox ingest to BaseX

**Labels:** `ready-for-agent`. No `bug` or `enhancement`. No comments. Source: `gh issue view 1 -R sematula/fedblog`.

**Body shape:** spec. The body uses the to-spec headings: Problem Statement, Solution, User Stories, Implementation Decisions, Testing Decisions, Out of Scope, Further Notes.

**Work already done:** yes, as the original spec increment.

The spec asked for an Application actor, Follow, inbox ingest of Create/Update/Delete of Article and Note into BaseX keyed by ActivityPub object id, unsigned local GET, signature checks when a signature is present, configurable preferred username, ignored duplicate activity ids, and a surviving hello-article path. Rigorous private-federation security was out of scope.

Closed tickets that implemented that increment:

- [#2 fedblog Application actor](https://github.com/sematula/fedblog/issues/2), closed 23 December 2026, landed at `65929dd`. Actor GET, type `Application`, inbox and outbox, preferred username from configuration, unsigned local GET, `/api/pages/hello` still works. Source: issue #2 close comment; `crates/api/tests/actor.rs`; `README.md`.
- [#3 fedblog Follow and inbox](https://github.com/sematula/fedblog/issues/3), closed 24 December 2026, landed at `15c5e97`. Outbox Follow, inbox POST, remote instance tracking, signature verification when a Signature header is present. Source: issue #3 close comment; `crates/api/src/lib.rs` `application_inbox`; `crates/api/tests/inbox.rs`.
- [#4 Ingest Create to BaseX](https://github.com/sematula/fedblog/issues/4), closed 24 December 2026, landed at `bf3ee82`. Create of Article stores DocBook `article`; Create of Note stores a small XML note; keyed by object id; second Create with the same object id does not duplicate. Source: issue #4 close comment; `crates/api/tests/ingest.rs`.
- [#5 Ingest Update, Delete, and duplicates](https://github.com/sematula/fedblog/issues/5), closed 24 December 2026, landed at `d92356d`. Update replaces, Delete withdraws, repeated activity id is ignored. Source: issue #5 close comment; `crates/api/tests/ingest.rs`.

`#1` has those four issues as GitHub sub-issues, all closed. Source: `gh api repos/sematula/fedblog/issues/1/sub_issues`.

Current tree still matches that increment. `application_inbox` verifies a signature only when the header is present, then calls `ingest_activity`. `ingest_object` stores Article and Note without consulting `federation/follows/`. Source: `crates/api/src/lib.rs`. `README.md` records the same behaviour.

**Still live after later closed tickets?** No, not as remaining spec work. Later closed tickets `#2`–`#5` implemented the spec. Later closed `#7` recorded an accepted Follow; that was follow-on work, not an unfinished `#1` story. The remaining ingest bar that `#1` left out of scope is open ticket `#8`, which requires signed delivery from a followed actor. `#1` stays open as a parent spec whose children closed. The map on [#9](https://github.com/sematula/fedblog/issues/9) still lists this as fog: whether `#1` is a live spec or already implemented.

**Standards missed:**

- Triage: `ready-for-agent` without a category role.
- Triage: no agent brief comment. The spec body is the original contract, not an `## Agent Brief`.
- Tracker hygiene for a finished spec: the issue is still `ready-for-agent` after the described work landed. Closed issues stay as history per the map notes; this inventory does not close it.
- Spec durability: Problem Statement still says fedblog has no Application actor, no inbox, and ingested content never lands in BaseX. Implementation Decisions still say fedblog Compose today only runs BaseX. Both are false on the current tree (`README.md`, `compose.yaml`, `crates/api`).

## #6 Preserve unrecognized XML in the article editor round trip

**Labels:** none. Source: `gh api repos/sematula/fedblog/issues/6`.

**Body shape:** raw request. Headings are `## Why` and `## Acceptance criteria`. That is not the to-spec template, not the to-tickets issue template (`## What to build`, optional `## Parent`, `## Blocked by`), and not an agent brief.

**Work already done:** no.

`parse_article` rejects unexpected article attributes other than `version`, unexpected children, attributes on `title`/`section`/`para`, and nested elements inside a paragraph. `write_article` emits only title, sections, and plain paragraphs. Source: `crates/editor/src/document.rs`. The Article tab loads through `parse_article` and saves through `write_article`. Source: `crates/editor/src/main.rs`. Document tests cover rejection of nested `emphasis` and a late section title; they do not cover preservation of an unrecognized attribute or element. `docs/representation-and-projection.md` still describes the Article-tab path as lossy. `README.md` Progress still lists `psp:rid` and `psp:tid` as ahead.

The first acceptance criterion allows either preservation or an explicit lossy label with Raw as the preservation path. Neither alternative is in the tree: the Article tab is not labeled lossy in the editor UI sources searched, and parse still fails on unrecognized structure.

**Standards missed:**

- Triage: unlabeled, so never triaged. No category, no state.
- Ticket: no `## What to build`. First criterion is an unresolved choice (`or`), so an AFK agent would have to pick the product behaviour.
- Ticket: cites `crates/editor/src/document.rs`, which the ticket skill says to avoid because paths go stale.
- Brief: no current/desired behaviour, key interfaces, or out-of-scope block in brief form. The last sentence scopes PSP adoption out, which is useful, but the body is not a brief.
- Spec: no user stories, implementation decisions, or testing decisions.

The described work is still live.

## #8 Ingest only signed delivery from a followed actor

**Labels:** `ready-for-agent`. No `bug` or `enhancement`. No comments. Source: `gh issue view 8 -R sematula/fedblog`.

**Body shape:** ticket. Headings include `## What to build` and `## Acceptance criteria`. Blocking is written as prose at the top rather than `## Blocked by`. Native GitHub blocked-by edges exist for closed `#5` and `#7`. Source: `gh issue view 8 -R sematula/fedblog --json blockedBy`. Open blocker count is 0. Source: `gh api repos/sematula/fedblog/issues/8 --jq .issue_dependencies_summary`.

**Work already done:** no.

Acceptance requires signed Create/Update/Delete from a followed Application to ingest, and unsigned or unfollowed delivery to leave BaseX unchanged. Current inbox code:

- Unsigned POST is accepted. Ingest tests POST Create, Update, and Delete with no Signature header and expect `202 ACCEPTED` plus BaseX changes. Source: `crates/api/tests/ingest.rs`.
- Signature verification runs only when the Signature header is present. Source: `crates/api/src/lib.rs` `application_inbox`.
- `ingest_object` and `withdraw_object` do not read recorded Follows. Follow recording writes `federation/follows/` on Accept. Source: `crates/api/src/lib.rs`; `crates/api/tests/follow.rs`.
- `#7` close comment states unsigned Create, Update, and Delete still ingest, and names `#8` as that later bar.

Named blockers in the body are no longer open:

- Parent [#19 End-to-end publish to BaseX](https://github.com/sematula/dev-seanmatula.com/issues/19) closed 26 December 2026.
- fedblog `#5` closed 24 December 2026.
- fedblog `#7` closed 26 December 2026.

The body's "Do not start this during the current publication increment" instruction is stale against those closures. The work itself is not done.

**Standards missed:**

- Triage: `ready-for-agent` without a category role.
- Triage: no agent brief comment.
- Ticket: blocking edges are native for `#5` and `#7`, which the ticket skill allows in place of a `## Blocked by` section. The remaining miss is stale prose that still says the ticket is blocked and must not start.
- Ticket: otherwise close to the current template. `What to build` is end-to-end behaviour. Acceptance criteria are testable at inbox POST and BaseX read.

## Method

- Listed open and closed issues with `gh issue list -R sematula/fedblog`.
- Read bodies, labels, and comments with `gh issue view -R sematula/fedblog`.
- Confirmed `#1` sub-issues and `#8` native blockers with `gh api` / `gh issue view --json blockedBy`.
- Read parent `#19` with `gh issue view 19 -R sematula/dev-seanmatula.com`.
- Read implementation and tests under `crates/api` and `crates/editor`, plus `README.md` and `docs/representation-and-projection.md`.
- Did not run the live BaseX test suite for this inventory. Claims about current ingest and editor behaviour rest on the sources above at `d26f685`.
