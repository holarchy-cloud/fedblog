# Architecture handoff assessment: fedblog

Bounded reading of the fedblog tree against the architectural handoff reconciled on 24 December 2026, refreshed against the tree on 26 December 2026. This note does not authorize ingest, write-back, or editor rewrites. Parent end-to-end publish stays on its own track.

## Alignment

| Finding | Confidence | Significance | Consequence |
| --- | --- | --- | --- |
| fedblog does not read Presence tables. `AGENTS.md` | high | high | none |
| BaseX XML storage is an application choice. [ADR 0001](../adr/0001-ingested-objects-stored-as-xml-keyed-by-activitypub-id.md) | high | high | none |
| Application actor document is served. `crates/api/src/lib.rs` | high | medium | none |
| The Application Follows a remote Application and accepts inbox POST. `crates/api/src/lib.rs` | high | high | none |
| Inbox Create, Update, and Delete of Articles and Notes store XML in BaseX keyed by ActivityPub object id. Repeated activity ids are ignored. `crates/api/tests/ingest.rs` | high | high | none |
| Storage, editor, and ActivityPub exchange are already described as distinct. `docs/architecture-direction.md` | high | medium | none |

## Discrepancies and gaps

| Finding | Confidence | Significance | Consequence |
| --- | --- | --- | --- |
| Write-back to Presence is documented intent, not running code. Inbox delivery does not grant authority to modify a Presence-managed document. | high | high | later proving-ground objective |
| fedblog acknowledges Accept and tracks the remote instance. It does not record the accepted Follow. | high | medium | [fedblog #7](https://github.com/holarchy-cloud/fedblog/issues/7) after parent `#19` |
| Unsigned local inbox POST still succeeds. Signature checks run when a Signature header is present. | high | medium | [fedblog #8](https://github.com/holarchy-cloud/fedblog/issues/8) after `#7` |
| Article-tab save rebuilds XML from a narrow model and rejects unrecognized attributes and markup. `crates/editor/src/document.rs` | high | high | follow-up |
| `/api/pages/hello` has no participant authentication. `crates/api/src/lib.rs` | high | medium | later, with editor auth |
| Save checks well-formedness, not the DocBook profile. `README.md` | high | medium | later |
| PSP `rid`/`tid` appear in research and the README backlog, not in runtime. `docs/research/psp-page-schema.md` | high | low | preserve as local research |
| Ingest stores delivered objects. Public rendering, outbox reconcile, and a later projection lifecycle are not in the tree. | high | medium | after the publication proof |

## Follow-up

The preservation issue is the [Article-tab round trip](https://github.com/holarchy-cloud/fedblog/issues/6). Parent [end-to-end publish](https://github.com/holarchy-cloud/dev-holarchy/issues/19) remains the live deployment proof. After that, record the accepted Follow, then ingest only signed delivery from a followed actor. Write-back to Presence stays a later proving-ground objective.
