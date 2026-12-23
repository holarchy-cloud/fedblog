---
status: accepted
---

# Ingested objects are stored as XML keyed by ActivityPub id

fedblog stores ingested articles and notes as XML in BaseX. An article becomes a DocBook `article`. A note becomes a small XML note document; the note schema can be settled later. Each stored document is keyed by the ActivityPub object `id`, so a repeated `Create` or a later outbox reconcile does not create a second copy. Storage is distinct from representation: ActivityPub exchange stays JSON with HTML `content` for now. A later raw or XML exchange option is mid-term.
