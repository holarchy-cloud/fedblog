# fedblog

fedblog is alpha. Expect breaking changes.

A federated blog application: a participating application of [Presence Engine](https://github.com/sematula/presence-engine). It is first deployed as seanmatula.com. Deployment and local composition live in the parent repository, `sematula/dev-seanmatula.com`, which includes this repository as a submodule. fedblog never reads Presence's database; it consumes authorized content over ActivityPub. Presence Engine's direction is in its `docs/architecture-direction.md`.

The HTTP instance hosts an Application actor, Follows a remote Application, ingests delivered articles and notes into BaseX, and serves the DocBook editor API.

A DocBook editor. A page is an XML document in BaseX. This slice edits the hello-world article: a document title, sections and paragraphs in one editor, and the raw XML. The public site is not rendered here.

`crates/site`, the public site, is not in the workspace yet.

## Layout

| Path | Role |
| --- | --- |
| [`fixtures/hello.xml`](fixtures/hello.xml) | DocBook 5.2 `article` used as the seed. One `title`, one `section`, and the hello-world `para` inside that section. `version="5.2"`. |
| [`crates/api`](crates/api) | The only HTTP service. Tokio, Axum 0.8, and tower-http 0.6. It talks to BaseX with `reqwest` over rustls. |
| [`crates/editor`](crates/editor) | The editor. Dioxus 0.7, web renderer only (`dioxus/web`), compiled to WebAssembly. Fullstack, server, desktop, and mobile features are off. |

The editor and a later public reader share `crates/api`. Who may write is a later rule on that crate.

## Round trip

BaseX database `pages`, resource `hello.xml`.

- `GET /api/pages/hello` returns the resource as `application/xml`.
- `PUT /api/pages/hello` replaces that resource with the request body.

Load and Save work on either tab. Save from Article writes DocBook. Save from Raw sends the textarea as `application/xml`. BaseX rejects a body that is not well-formed XML, and the status line shows that failure. What the Article tab edits is under Progress.

The API listens on port 3000. GET `/a/<preferred-username>/` returns the Application actor document as `application/activity+json`. The preferred username comes from `APPLICATION_PREFERRED_USERNAME`. Actor IDs use `BASE_URL` (default `http://localhost:3000`). Unsigned local GET of the actor document succeeds. The document advertises inbox, outbox, and `publicKey` on this instance. POST `/a/<preferred-username>/outbox` with a Follow activity sends Follow to the remote Application inbox. POST `/a/<preferred-username>/inbox` accepts ActivityPub delivery. Unsigned local inbox POST succeeds. When a Signature header is present, the inbox verifies it. Create of an embedded Article stores a DocBook `article` in BaseX. Create of an embedded Note stores a small XML note document. Each ingested document is keyed by the ActivityPub object `id` in BaseX database `objects`. The resource name is the lowercase hex encoding of that id, plus `.xml`. A second Create with the same object id does not create a second document. Update of an Article or Note replaces the stored document with the same object id. Delete of an Article or Note withdraws that document. A repeated activity `id` is ignored. POST of Follow from the outbox stores that outgoing Follow in BaseX `federation/outgoing/`. Inbox Accept of a Follow this Application sent records that Follow locally, naming the remote Application actor id. A later Accept of the same Follow does not create a second Follow record. An Accept of a Follow this Application did not send does not record a Follow. Processed activity ids are recorded in BaseX database `federation`. Recorded Follows are stored in BaseX `federation/follows/`, keyed by the remote Application actor id. The instance records the remote instance of a followed or delivering actor in BaseX. Application keys persist in BaseX `federation/application.xml`. Hello articles stay in BaseX database `pages`, resource `hello.xml`.

`dx serve --web --port 8081` serves the editor. The page calls the API on the same hostname at port 3000. The API allows that browser origin (`http://127.0.0.1:8081` and `http://localhost:8081`).

The fixture is the seed. Compose does not create BaseX database `pages`. `GET /api/pages/hello` succeeds after the first successful save of `pages/hello.xml`. The database holds the last successful save, so the stored article and the fixture can differ. BaseX omits the XML declaration on GET. The writer emits it. After the editor checks, the stored article is title `Hello`, a section `Greeting` with `Hello, world.` and `Testing 2nd Para.`, and a section `Next` with `More.`

## Progress

The article editor loads, edits, and saves `pages/hello.xml`.

- Document title is a text field. It is the article `title`.
- The body is one TipTap document. Each section is a title followed by paragraphs. Enter in a paragraph adds a paragraph. Enter in a section title moves into the following paragraph. Add section appends a section. An empty section title is left out of the XML.
- The Raw tab edits that same document as XML. Save from either tab writes the resource. Save checks well-formedness through BaseX and does not run the DocBook schema.
- The Rust document model (`parse_article` / `write_article` in `crates/editor/src/document.rs`) is the XML. TipTap JSON is the editing surface. `getHTML()` is not the page.
- The TipTap bundle is the MIT core at 3.35.0 (`@tiptap/core`, document, paragraph, text, placeholder, and `@tiptap/pm`), built with esbuild into `crates/editor/assets/article-body.js`.

Still ahead: lists, the HTML-style table, figures, links, inline elements, `psp:rid` and `psp:tid`, schema validation on save, and the public HTML render. The comparison that chose this editor is `docs/research/xml-document-editors.md`. The page vocabulary is `docs/research/psp-page-schema.md`.

## Run

BaseX is the Compose service in [`compose.yaml`](compose.yaml). It listens on `http://localhost:8080`. Copy `.env.example` to `.env` and set `BASEX_ADMIN_PASSWORD` and `APPLICATION_PREFERRED_USERNAME`. The API reads those variables, `BASE_URL` (default `http://localhost:3000`), `BASEX_URL` (default `http://localhost:8080`), and `BASEX_USER` (default `admin`).

```sh
cp .env.example .env   # once; set BASEX_ADMIN_PASSWORD and APPLICATION_PREFERRED_USERNAME
docker compose up -d --build
```

That starts BaseX and the HTTP instance. The API listens on `http://localhost:3000` and talks to BaseX at `http://basex:8080`.

To run the API on the host against the BaseX container:

```sh
docker compose up -d basex
set -a
. ./.env
set +a
cargo run -p api
```

In another shell, from `crates/editor`, after the `wasm32-unknown-unknown` target and the Dioxus 0.7 `dx` CLI are installed:

```sh
dx serve --web --port 8081
```

Open the address `dx serve` prints.

The parent repository, `sematula/dev-seanmatula.com`, includes this compose file in its seanmatula.com deployment composition.

## License

fedblog is licensed under the [Business Source License 1.1](LICENSE) (`BUSL-1.1`). Production use is allowed, except offering fedblog, or a substantially similar hosted blog, as a commercial service to third parties. On 2030-12-26, or the fourth anniversary of the first public distribution of a version, whichever comes first, that version converts to the Apache License, Version 2.0. Presence Engine remains AGPL-3.0; the two programs communicate over ActivityPub.
