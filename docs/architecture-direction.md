# fedblog: architectural direction

This is architectural intent, not a finalized technical specification.

## Storage and representation

fedblog stores ingested articles and notes as XML in BaseX. That store is independent of how a document is rendered for a reader, an editor, or an ActivityPub response.

Inbox and outbox exchange with Presence Engine, and with the wider Fediverse, uses ActivityPub. The default representation is HTML in standard ActivityStreams `content`. A later extension may request a raw or XML representation when the full stored document must move between parties that understand it. Near-term work uses existing ActivityPub objects and transforms them into the local XML store.
