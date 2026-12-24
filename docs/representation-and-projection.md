# Representation and projection

fedblog keeps storage, editing, and ActivityPub exchange distinct. Presence architecture for shared projections lives in the Presence repository. This note covers fedblog's own representations.

## Decisions

- Ingested articles and notes are stored as XML in BaseX, keyed by ActivityPub object `id`. See [ADR 0001](adr/0001-ingested-objects-stored-as-xml-keyed-by-activitypub-id.md).
- ActivityPub exchange stays JSON with HTML `content` for now.
- BaseX is fedblog's store. It is not a Presence requirement and not a replica of Presence's Yugabyte database.
- fedblog materializes the objects it needs. It does not assume a complete copy of Presence.

## Current representations

The live editor slice loads and saves `pages/hello.xml`. The Article tab round-trips a narrow model of title, sections, and plain paragraphs (`crates/editor/src/document.rs`). Unrecognized attributes and markup are rejected or dropped on that path. The Raw tab can save well-formed XML without that model.

That Article-tab path is lossy. A preservation-oriented editor is a design objective, not current behavior.

## Design objectives

- Preserve unrecognized but valid XML structures the editor does not understand.
- Keep `psp:rid` and `psp:tid` only as local research findings unless a later fedblog decision adopts them. Presence does not require PSP schemas.
- Treat HTML `content` and any later XML exchange as projections, not as fedblog's internal model.

## Research questions

- Which ingested ActivityPub objects become DocBook articles versus a note schema.
- How a later write-back to Presence would submit an edited projection without claiming a full authoritative replacement.
