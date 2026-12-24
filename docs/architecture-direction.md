# fedblog: architectural direction

This is architectural intent, not a finalized technical specification. Distinguish decisions, design objectives, and research questions. Presence principles, persistence boundaries, authorization, and the Presence Engine profile live in the Presence repository.

## Role

fedblog is a participating application of Presence Engine. Its current increment is to host an Application actor and ingest authorized publication. Authoring XML and writing back to Presence are later proving-ground objectives, not current behavior.

fedblog may host its own Application actor. That actor is not a Presence-hosted integration actor, and it is not the participant on whose behalf content was created.

## Persistence autonomy

fedblog chooses BaseX for its own store. That choice is application-specific. fedblog never reads Presence tables. It consumes authorized content over ActivityPub and keeps serving previously ingested content if Presence is unavailable.

Private editor state, public rendering, and any later search index stay in fedblog unless a demonstrated requirement publishes them through Presence.

## Storage and representation

fedblog stores ingested articles and notes as XML in BaseX. That store is independent of how a document is rendered for a reader, an editor, or an ActivityPub response. See [representation and projection](representation-and-projection.md).

Inbox and outbox exchange with Presence Engine, and with the wider Fediverse, uses ActivityPub. The default representation is HTML in standard ActivityStreams `content`. A later extension may request a raw or XML representation when the full stored document must move between parties that understand it. Near-term work uses existing ActivityPub objects and transforms them into the local XML store.

Write-back to Presence, when it exists, will use a documented ActivityPub surface. Which surface that is remains open. Inbox delivery of a federated activity does not grant fedblog authority to modify a Presence-managed document.

## PSP and Axonn

fedblog research has explored a DocBook page profile and PSP `rid`/`tid` attributes. Those notes are local findings. They are not Presence requirements, and this direction does not start PSP or Axonn work.
