# fedblog

fedblog is a federated blog application and a participating application of Presence Engine. A deployment is an instance that hosts an Application actor. That actor receives authorized articles and notes over ActivityPub and stores them locally.

## Language

**Instance**:
The Fediverse server that hosts the deployment's Application actor, identified by one public domain. It tracks other instances so inboxes and outboxes can interact.
_Avoid_: Site, tenant, node, server (when meaning this host)

**Participating application**:
An independently developed program that participates with Presence through published contracts. fedblog is one, and it hosts an Application actor.
_Avoid_: consuming application, application (when meaning the program), client, frontend

**Application**:
The ActivityPub `Application` actor hosted by a fedblog instance. It has its own inbox and outbox, and it receives content from a followed actor.
_Avoid_: Subscriber actor, bot, client, fedblog actor, application (when meaning fedblog itself)

**Projection**:
A derived representation of Presence or fedblog information constructed for a reader, editor, or ActivityPub exchange.
_Avoid_: cache (when meaning a semantic projection), replica (when the copy is selective)
