# fedblog

fedblog is a federated blog application. A deployment is an instance that hosts an Application actor. That actor receives authorized articles and notes over ActivityPub and stores them locally.

## Language

**Instance**:
The Fediverse server that hosts the deployment's Application actor, identified by one public domain. It tracks other instances so inboxes and outboxes can interact.
_Avoid_: Site, tenant, node, server (when meaning this host)

**Application**:
The ActivityPub `Application` actor hosted by a fedblog instance. It has its own inbox and outbox, and it receives content from a followed actor.
_Avoid_: Subscriber actor, bot, client, fedblog actor
