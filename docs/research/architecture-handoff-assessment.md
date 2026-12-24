# Architecture handoff assessment: fedblog

Bounded reading of the fedblog tree against the architectural handoff reconciled on 24 December 2026. This note does not authorize ingest, write-back, or editor rewrites. Current inbox-ingest tickets stay on their own track.

## Alignment

| Finding | Confidence | Significance | Consequence |
| --- | --- | --- | --- |
| fedblog does not read Presence tables. `AGENTS.md` | high | high | none |
| BaseX XML storage is an application choice. [ADR 0001](../adr/0001-ingested-objects-stored-as-xml-keyed-by-activitypub-id.md) | high | high | none |
| Application actor document is served. `crates/api/src/lib.rs` | high | medium | none |
| Storage, editor, and ActivityPub exchange are already described as distinct. `docs/architecture-direction.md` | high | medium | none |

## Discrepancies and gaps

| Finding | Confidence | Significance | Consequence |
| --- | --- | --- | --- |
| Inbox, Follow, ingest, and write-back are documented intent, not running code. Actor inbox/outbox URLs are advertised only. `crates/api/src/lib.rs` | high | high | existing ingest tickets |
| Article-tab save rebuilds XML from a narrow model and rejects unrecognized attributes and markup. `crates/editor/src/document.rs` | high | high | follow-up |
| `/api/pages/hello` has no participant authentication. `crates/api/src/lib.rs` | high | medium | later, with editor auth |
| Save checks well-formedness, not the DocBook profile. `README.md` | high | medium | later |
| PSP `rid`/`tid` appear in research and the README backlog, not in runtime. `docs/research/psp-page-schema.md` | high | low | preserve as local research |
| No selective-materialization or projection lifecycle code yet, because ingest is not live. | high | medium | after ingest |

## Follow-up

The preservation issue is the [Article-tab round trip](https://github.com/sematula/fedblog/issues/6). Ingest remains the current increment. Write-back to Presence stays a later proving-ground objective.
