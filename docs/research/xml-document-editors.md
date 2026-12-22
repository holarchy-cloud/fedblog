# XML document editors for a DocBook page

Edit the page as DocBook, and split the editing surface. A Dioxus form owns the simple elements. A rich structured editor earns its cost only where the content is mixed: nested inlines, lists, and the HTML-style DocBook table. The bytes stored in BaseX stay a DocBook 5.2 `article`. For that mixed slice, use **ProseMirror** through **Tiptap's open-source core** (`@tiptap/core` 3.35.0, MIT), mounted as a vanilla-JavaScript island on a DOM element. The schema and the XML serializer are application code. Tiptap documents HTML, ProseMirror JSON, and Markdown as outputs. It does not ship a DocBook writer, and `getHTML()` is not the page.

The profile those elements come from is the constrained DocBook 5.2 `article` in `docs/research/psp-page-schema.md`. Root `article` is in `http://docbook.org/ns/docbook` with `version="5.2"`. `psp:rid`, `psp:tid`, `xml:id`, and `xlink:href` have to survive, and the saved document has to stay well-formed XML that RELAX NG can validate. This note does not choose a new vocabulary.

The hello-world slice is now in the tree. The document title stays a Dioxus field. Sections and paragraphs share one TipTap document, and `crates/editor/src/document.rs` writes that slice back as DocBook. Current status is the Progress section of `README.md`. Inlines, lists, tables, figures, links, and `psp:tid` are still outside the editor schema, so this note still does not claim those attributes survive a round trip.

## Revision read

Read on 24 November 2026. Where a page states its own date, that date is below. Where it does not, the fetch date is this one.

| Source | What it says |
| --- | --- |
| `crates/editor/Cargo.toml` in this repo | `dioxus` requirement `0.7`, feature `web` enabling `dioxus/web` |
| npm `@tiptap/core` 3.35.0, published 2026-11-20; GitHub release `v3.35.0` the same day; `packages/core/package.json` at that tag | MIT. Peer `@tiptap/pm` 3.35.0. Repository pushed 2026-11-23 |
| npm `prosemirror-model` 1.25.13, published 2026-11-08 | MIT. Repository field points at `code.haverbeke.berlin`. Changelog on prosemirror.net dates `prosemirror-view` 1.43.0 and `prosemirror-markdown` 1.14.0 at 2026-11-19 |
| npm `lexical` 0.53.0, published 2026-10-28; GitHub release the same day | MIT. Repository pushed 2026-11-24 |
| Dioxus 0.7 web and escape-hatch guides | `document::eval` and `web-sys`. The pages do not state a last-updated date |

## Where a rich editor is the right tool

A form is the editor when the element is a fixed set of fields: the article `title`, a `section` and its `title`, a `para` whose children are text plus one or two inlines, a `link` (`linkend` or `xlink:href`), a `figure`'s title and `imagedata`, a bibliography entry. Binding those to Dioxus state and writing the element back into the document does not require a document framework.

A structured editor is the editor when the region is a tree the user reshapes: a `para` or `section` with nested `emphasis`, `phrase`, `code`, `literal`, `footnote`, and `link`; an `itemizedlist`, `orderedlist`, or `variablelist` inside that region; the one HTML-style `table` (`caption`, `col`, `colgroup`, `thead`, `tbody`, `tr`, `th`, `td` in the DocBook namespace). That is the cost that pays for a schema, a selection model, and commands. The editor's top node is that region, not a second `article`. On save, the application writes DocBook elements and copies the attributes the schema was taught (`psp:tid`, `xml:id`, `xlink:href`). BaseX still validates the assembled page.

The document title stays a field. The body is one TipTap document: a sequence of sections, each a title and its paragraphs. That is the slice in `crates/editor`. Mixed inlines, lists, and the table are why that body is TipTap. The Raw tab is the XML source. The mixed region stays an island inside the Dioxus page.

## What to mount

**Simple elements, and the outline of the article.** Dioxus components in `crates/editor`. The host is already `dioxus` 0.7 compiled for the web. No JavaScript editor is required for a title, a link, or a figure's metadata.

**Complex sections.** `@tiptap/core` and `@tiptap/pm` from the open-source distribution, major version 3. The install guide's vanilla JavaScript path constructs `new Editor({ element, extensions, content })` against a DOM element. Official install guides also cover React, Next, Vue 3, Vue 2, Nuxt, Svelte, Alpine.js, and PHP. Angular and Solid are listed as community efforts. There is no Dioxus guide. The React and Vue packages are the wrong binding for this page: the editor is an island, and the page is `dioxus/web`.

The node API is the schema. A node extension sets `content`, `marks`, `group`, and `inline`, and maps them to ProseMirror. `parseHTML` maps to `parseDOM`. `renderHTML` maps to `toDOM`. `addAttributes` maps to `attrs`. An optional `schemaSpec` accepts a ProseMirror `SchemaSpec` when several editors must share one structure. The schema guide says the schema is strict: an element or attribute with no extension is dropped, and the output guide says disallowed tags and attributes are thrown away. `psp:tid` survives only when the extension declares it and the serializer writes it.

Define DocBook inlines that must nest (`emphasis` around `code`, a `link` around `emphasis`) as inline nodes with a content expression. ProseMirror's own guide stores ordinary inline markup as a flat sequence of text with marks attached, keeps a single canonical representation, and gives each mark a `toDOM` that is one wrapping tag. That model is the right one for a bold span. It is a poor fit for a vocabulary whose inlines are real elements with their own attributes and with children. The shipped Starter Kit is an HTML vocabulary. The DocBook slice replaces it with extensions written for this profile.

Serialization back to the page is not `editor.getHTML()` and not `editor.getJSON()`. Those are the two methods the output guide documents for storing content, alongside Y.js and Markdown (including a Conversion REST API and `@tiptap/static-renderer`). ProseMirror's reference manual adds the underlying facts: `Node.toJSON` is the built-in JSON form, and `DOMSerializer` writes DOM nodes. A `DOMOutputSpec` array may prefix an element name with a namespace URL and a space, and a tag parse rule has a `namespace` field. `ParseOptions` collapse whitespace the way HTML does unless `preserveWhitespace` is set. The maintainer's statement on the project forum is that a custom format needs a serializer written for that format, and that `DOMSerializer` does not choose the string encoding. `prosemirror-markdown` 1.14.0 shows that a non-HTML serializer can exist as a package. The package that exists is Markdown.

Tiptap's MIT license covers the open-source editor. The Pro license, last updated 20 October 2026, covers Pro extensions, Pro UI components, Pro templates, and other add-ons under a subscription, and says MIT-licensed software is not Pro Software. The repository README says Pro extensions need a subscription. This editor uses the MIT core only.

**Source view, for the whole document when the form is the wrong tool and a section editor is too much.** CodeMirror 6 with `@codemirror/lang-xml` 6.1.0 (MIT). The buffer is the XML string, so a namespace and an attribute the schema has never heard of survive because nothing rewrites them. The package README documents schema-based completion through `ElementSpec` and `AttrSpec`. It highlights and completes. It does not render the article. The current textarea is the same job without completion.

**Dioxus host.** The 0.7 web guide says a web build compiles to WebAssembly and depends on `dioxus` and `dioxus-web`. The same guide and the escape-hatch guide show `document::eval` running JavaScript, with `dioxus.send` / `dioxus.recv` for messages, and `web-sys` for typed DOM calls, including `getElementById`. That is enough to own a `div`, start the island after the element exists, and exchange the XML string. The guides do not describe how a Dioxus re-render treats DOM that JavaScript created inside that `div`. See the last section.

## Why this stack

ProseMirror is the document model with a published schema language, a namespace field on parse rules, and a namespace prefix on DOM output. Tiptap 3 is the maintained vanilla wrapper around that model: release `v3.35.0` on 20 November 2026, repository pushed 23 November 2026, MIT in `LICENSE.md` and in `packages/core/package.json`. The page can load it without React. The application still writes the DocBook schema and the XML serializer. That work is the same order of magnitude for every permissive editor below. ProseMirror is the one whose manual already names the extension points.

Lexical 0.53.0 (MIT, 28 October 2026, repository pushed 24 November 2026) is the closest alternative. The core is framework-agnostic, the quick start is vanilla JavaScript, and `@lexical/react` is the React binding. Custom nodes extend `ElementNode`, `TextNode`, or `DecoratorNode`. JSON (`EditorState.toJSON`) is the documented save format. HTML export goes through `$generateHtmlFromNodes`. Markdown is a separate package. The serialization guide says a link is an element with children and that bold is a format value on a text node. The 0.53.0 release notes mark declarative node structure (`$config` keys `inline` and `children`) as experimental. No page read in this pass describes an XML namespace match or a DocBook serializer.

The GPL editors are maintained and, in CKEditor's case, explicitly able to swap the data format. Their open-source terms are GPL-2.0-or-later. This note prefers MIT, Apache, or BSD for an editor embedded in an application whose license is not recorded here. That is a selection rule, not a conclusion about what the GPL would require of this repository.

## Comparison

| Editor | License | Document model | XML and namespaces | Custom schema | Host | Maintenance |
| --- | --- | --- | --- | --- | --- | --- |
| Tiptap core 3.35.0 | MIT. Pro extensions, Pro UI, and Cloud are separate paid products | ProseMirror document. Default exports HTML and JSON | No DocBook serializer. Undeclared attributes are dropped. Namespace-aware DOM is ProseMirror's, below | Node, mark, and `schemaSpec` are documented | Vanilla JS on a DOM element. React, Vue, Svelte are optional bindings | Release 20 November 2026 |
| ProseMirror `prosemirror-model` 1.25.13 | MIT (npm metadata and the archived GitHub `LICENSE`) | Tree of blocks. Inline markup defaults to a flat mark set | `DOMSerializer` writes DOM. Parse rules have `namespace`. Output specs accept a namespace URL prefix. String encoding is the caller's | `Schema` / `SchemaSpec` is the product | Framework-agnostic. The view talks to the DOM | Changelog through 19 November 2026. npm repository field is `code.haverbeke.berlin`. The GitHub meta repository is archived and points there (move announced done 1 April 2026). `prosemirror-tables` on GitHub was still unarchived, pushed 18 June 2026 |
| Lexical 0.53.0 | MIT | Immutable node tree under `RootNode`. Text formats are values on text nodes | Documented serializers are JSON, HTML, and Markdown | Custom nodes and, as experimental in 0.53.0, declarative structure | Vanilla JS and official React bindings | Release 28 October 2026; repository pushed 24 November 2026 |
| Slate `slate` 0.147.4, `slate-react` 0.147.6 | MIT | Custom node tree. The project describes itself as beta | No XML serializer in the pages read | Plugins define behavior; the core is the model | README: a `contenteditable` implementation on React. npm also publishes `slate-dom` 0.147.3; its role was not read | `slate-react` 11 November 2026. Introduction page says "Last updated 4 years ago" |
| CKEditor 5 49.1.0 | Dual: GPL-2.0-or-later (`COPYING.GPL`) or a commercial license from CKSource, in `packages/ckeditor5/LICENSE.md`. Some bundled libraries are ISC or MIT, listed in that file. The LTS-only distribution is commercial, and the docs say it cannot be used under the GPL. Premium features are commercial | Custom model. Default data format is HTML via `HtmlDataProcessor` | `DataProcessor` is the documented swap point. The API text recommends staying with HTML | `Schema.register` / `Schema.extend` | JavaScript widget, mounted on a DOM element | Release `v49.1.0` published 4 November 2026. Repository pushed 24 November 2026 |
| TinyMCE 8.10.2 | GPL-2.0-or-later, or commercial. Self-hosted config uses `license_key: 'gpl'` or a `T8LK:` key. The 5-to-8 migration guide says 5 was LGPL-2.1 and 8 is GPL-2.0-or-later or commercial | HTML document inside the editor | `getContent()` returns cleaned HTML. `setContent` parses and filters against the editor schema | HTML schema (valid elements), not an XML vocabulary | JavaScript widget on a textarea or selector. README names React, Vue, and Angular integrations | Changelog 8.10.2 dated 11 November 2026 |
| Quill 2.0.3 | BSD-3-Clause | Parchment blots over the DOM. Delta (a JSON subset) is the document and the change format | The Parchment guide says Quill cannot support arbitrary DOM trees. One canonical tree per document | Custom blots and attributors via `Quill.register` | Framework-agnostic script. Framework wrappers are not the project's packages | npm 2.0.3 published 30 November 2024. Repository pushed 25 July 2025 |
| BlockNote `@blocknote/core` 0.57.0 | MPL-2.0 for the core. README: `packages/xl-*` / `@blocknote/xl-*` are GPL-3.0, with a commercial license offered where GPL-3.0 does not fit | Block tree, on ProseMirror and Tiptap. Not an independent model | Inherits Tiptap's HTML and JSON. A block document is not a DocBook tree | Custom blocks on top of the Tiptap schema | React, per the repository description | Release 0.57.0 on 30 October 2026. Repository pushed 24 November 2026 |
| Milkdown `@milkdown/core` 7.23.0 | MIT | ProseMirror plus remark. README: a WYSIWYG Markdown editor | Markdown is the format | Plugins on that Markdown stack | JavaScript. Not a Dioxus component | npm 7.23.0 published 27 October 2026. Repository pushed 23 November 2026 |
| Editor.js `@editorjs/editorjs` 2.31.7 | Apache-2.0 (`LICENSE` on branch `next`) | A list of blocks. Each block is its own plugin | README: clean JSON, rather than HTML markup | Custom block tools | Browser script | npm 2.31.7 published 17 September 2026. GitHub `v2.32.0-rc.4` published 16 November 2026. Repository pushed 24 November 2026 |
| Xonomy | MIT, stated in the manual and on the GitHub license | XML tree, edited through menus and drag-and-drop, with a running-text mode for mixed content | Manual: namespaces and mixed content. One editor and one document per page | A document specification, described as roughly a DTD plus JavaScript validation | Embeddable script in a web page | Manual last updated 3 April 2018, for version 3.5.0. Newest commit returned for `master`: 24 April 2022, message "Update README.md" |
| Texture | MIT, stated in the repository README | Substance document. README: the Dar format, a stricter form of JATS Archiving green 1.1 | Reads and writes that JATS profile. It is not a DocBook schema | Fixed to that JATS profile | A research-article tool, not a section widget | Newest GitHub release: `v2.3`, pre-release, published 12 April 2019. Newest commit returned for the default branch: 9 August 2019 |
| Fidus Writer | AGPL-3.0. `LICENSE` is the Affero GPL version 3. README: original code under that license; some third-party libraries under other open-source terms | An academic editor (citations, formulas). Repository topics include JATS | JATS is an export target named by the project. The internal model was not read | Not a schema you point at DocBook | A collaborative web application | Stable tag `v4.1.17` published 8 August 2026. `v5.0.0-alpha3` published 20 October 2026. Newest commit returned: 12 November 2026 |
| CodeMirror `@codemirror/lang-xml` 6.1.0 | MIT | The text buffer, with a Lezer XML grammar | The string is the document, so namespaces and unknown attributes are the user's text. Completion can be given an element list | `ElementSpec` / `AttrSpec` for completion, not for a validated content model | JavaScript editor on a DOM element. Same island pattern as Tiptap | Package version 6.1.0 published 6 March 2024; npm record modified 13 April 2026. CodeMirror core (`@codemirror/state` 6.7.6) was modified on the registry 22 September 2026. GitHub package repos archived 15 April 2026; the Forgejo project page is `code.haverbeke.berlin/codemirror/lang-xml` |

Oxygen XML Web Author, Fonto, and Xeditor are out of scope. Oxygen's Web Author EULA says the software is licensed, not sold, and forbids modification and redistribution. Fonto's May 2019 EULA grants a paid, non-transferable license and forbids redistribution and derivative works. Xeditor's product page at Fabasoft describes a professional online XML editor and a sales demo, and it does not publish an open-source license or a source repository.

## Sources

**This repository**

- `crates/editor/Cargo.toml`, `dioxus` `0.7` with feature `web`.
- Page vocabulary: `docs/research/psp-page-schema.md`.

**Tiptap**

- Repository README and MIT `LICENSE.md`. https://github.com/ueberdosis/tiptap and https://github.com/ueberdosis/tiptap/blob/main/LICENSE.md
- Release `v3.35.0`, published 2026-11-20. https://github.com/ueberdosis/tiptap/releases
- `@tiptap/core` 3.35.0 package metadata, license MIT, published 2026-11-20. https://www.npmjs.com/package/@tiptap/core and `packages/core/package.json` at tag `v3.35.0`
- `@tiptap/pm` re-exports ProseMirror under MIT. https://www.npmjs.com/package/@tiptap/pm
- Install guides, including vanilla JavaScript, React, Vue, Svelte, and the community list. The pages do not state a last-updated date. Fetched 24 November 2026. https://tiptap.dev/docs/editor/getting-started/install and https://tiptap.dev/docs/editor/getting-started/install/vanilla-javascript
- Schema, including the statement that undeclared elements and attributes are unavailable. Fetched 24 November 2026; the page does not state a last-updated date. https://tiptap.dev/docs/editor/core-concepts/schema
- `schemaSpec` on the editor. https://tiptap.dev/docs/editor/api/editor
- Node API (`content`, `inline`, `parseHTML`, `renderHTML`, `addAttributes`). https://tiptap.dev/docs/editor/extensions/custom-extensions/create-new/node
- Output guide: JSON, HTML, Y.js, Markdown, Conversion REST API. Fetched 24 November 2026; the page does not state a last-updated date. https://tiptap.dev/docs/guides/output-json-html
- Pro license, last updated 20 October 2026. https://tiptap.dev/pro-license

**ProseMirror**

- Guide, documents and schema, including the flat inline representation and JSON plus DOM serialization. Fetched 24 November 2026; the page does not state a last-updated date. https://prosemirror.net/docs/guide/
- Reference manual: `Schema`, `DOMParser`, `TagParseRule.namespace`, `DOMSerializer`, `DOMOutputSpec` namespace prefix, `toJSON`. Fetched 24 November 2026. https://prosemirror.net/docs/ref/
- Changelog: `prosemirror-model` 1.25.13 (2026-11-08), `prosemirror-view` 1.43.0 (2026-11-19), `prosemirror-markdown` 1.14.0 (2026-11-19). https://prosemirror.net/docs/changelog/
- npm `prosemirror-model` 1.25.13, license MIT, repository `https://code.haverbeke.berlin/prosemirror/prosemirror-model.git`, published 2026-11-08. https://www.npmjs.com/package/prosemirror-model
- Archived GitHub `LICENSE` (MIT text) and README pointing at the Forgejo move. https://github.com/ProseMirror/prosemirror
- Marijn Haverbeke, "ProseMirror's Migration to Forgejo", project forum, done 1 April 2026. https://discuss.prosemirror.net/t/prosemirrors-migration-to-forgejo/8974
- Marijn Haverbeke on the same forum: a custom format needs a serializer you write (18 April 2024, https://discuss.prosemirror.net/t/best-approach-to-save-documents-from-prosemirror/6363); `DOMSerializer` outputs a DOM structure and the string encoding is up to the caller (31 January 2025, https://discuss.prosemirror.net/t/export-an-document-as-xml/8177).
- Project site: open source, commercial use permitted. https://prosemirror.net/

**Lexical**

- Repository README and MIT `LICENSE`. https://github.com/facebook/lexical and https://github.com/meta/lexical/blob/main/LICENSE
- Release `v0.53.0`, 28 October 2026, including the experimental structure notes. https://github.com/meta/lexical/releases
- Introduction, nodes, vanilla quick start, React quick start, serialization. Fetched 24 November 2026; those pages do not state a last-updated date. https://lexical.dev/docs/intro and https://lexical.dev/docs/concepts/nodes and https://lexical.dev/docs/getting-started/quick-start and https://lexical.dev/docs/serialization/

**Slate**

- Repository description, beta notice, React description, MIT. https://github.com/ianstormtaylor/slate
- Releases: `slate@0.147.4` (26 October 2026), `slate-react@0.147.6` (11 November 2026). https://github.com/ianstormtaylor/slate/releases
- npm `slate` 0.147.4, published 2026-10-26. https://www.npmjs.com/package/slate
- npm `slate-dom` 0.147.3, license MIT. https://www.npmjs.com/package/slate-dom
- Introduction, "Last updated 4 years ago". https://docs.slatejs.org/

**CKEditor 5**

- Repository README, dual-license statement. https://github.com/ckeditor/ckeditor5
- `packages/ckeditor5/LICENSE.md` at tag `v49.1.0`. https://github.com/ckeditor/ckeditor5/blob/v49.1.0/packages/ckeditor5/LICENSE.md
- Release `v49.1.0`, published 2026-11-04. https://github.com/ckeditor/ckeditor5/releases
- License and legal terms, including GPL-2.0-or-later, the commercial license, the "`GPL`" key, and the LTS edition. Fetched 24 November 2026. https://ckeditor.com/docs/ckeditor5/latest/getting-started/licensing/license-and-legal.html and https://ckeditor.com/docs/ckeditor5/latest/getting-started/licensing/license-key-and-activation.html
- Editing engine and schema. https://ckeditor.com/docs/ckeditor5/latest/framework/architecture/editing-engine.html and https://ckeditor.com/docs/ckeditor5/latest/framework/deep-dive/schema.html
- `DataProcessor` and `HtmlDataProcessor`. https://ckeditor.com/docs/ckeditor5/latest/api/module_engine_dataprocessor_dataprocessor-DataProcessor.html and https://ckeditor.com/docs/ckeditor5/latest/api/module_engine_dataprocessor_htmldataprocessor-HtmlDataProcessor.html

**TinyMCE**

- Repository README: GPL-2.0-or-later. https://github.com/tinymce/tinymce
- `LICENSE.md` on the 8 release line. https://github.com/tinymce/tinymce/blob/release/8/LICENSE.md
- Changelog, 8.10.2 dated 2026-11-11. https://www.tiny.cloud/docs/tinymce/latest/changelog/
- npm `tinymce` 8.10.2, published 2026-11-11. https://www.npmjs.com/package/tinymce
- `getContent` returns cleaned HTML. https://www.tiny.cloud/docs/tinymce/latest/apis/tinymce.editor/ and https://www.tiny.cloud/docs/tinymce/latest/editor-save-and-submit/
- Zip quick start, `license_key: 'gpl'`. https://www.tiny.cloud/docs/tinymce/latest/zip-install/
- Migration from 5 to 8, license change from LGPL-2.1. https://www.tiny.cloud/docs/tinymce/latest/migration-from-5x-to-8x/

**Quill**

- Repository README and BSD-3-Clause `LICENSE`. https://github.com/slab/quill and https://github.com/slab/quill/blob/main/LICENSE
- Release `v2.0.3`, 30 November 2024. https://github.com/slab/quill/releases
- npm `quill` 2.0.3, published 2024-11-30. https://www.npmjs.com/package/quill
- Delta. https://quilljs.com/docs/delta/
- Parchment and the canonical-tree constraint. https://quilljs.com/docs/guides/cloning-medium-with-parchment
- Customization. https://quilljs.com/docs/customization/

**BlockNote and Milkdown**

- BlockNote README (ProseMirror and Tiptap; MPL-2.0 core; GPL-3.0 XL packages). https://github.com/TypeCellOS/BlockNote
- Release `v0.57.0`, 30 October 2026. https://github.com/TypeCellOS/BlockNote/releases
- npm `@blocknote/core` 0.57.0, license MPL-2.0, published 2026-10-30. https://www.npmjs.com/package/@blocknote/core
- Milkdown README (ProseMirror and remark, Markdown). https://github.com/Milkdown/milkdown
- npm `@milkdown/core` 7.23.0, MIT, published 2026-10-27. https://www.npmjs.com/package/@milkdown/core
- Release `v7.23.0`, published 2026-10-27. https://github.com/Milkdown/milkdown/releases/tag/v7.23.0

**Editor.js**

- README on branch `next`: block editor, JSON output. https://github.com/codex-team/editor.js
- `LICENSE`, Apache-2.0. https://github.com/codex-team/editor.js/blob/next/LICENSE
- npm `@editorjs/editorjs` 2.31.7, Apache-2.0, published 2026-09-17. https://www.npmjs.com/package/@editorjs/editorjs
- GitHub release `v2.32.0-rc.4`, published 2026-11-16. https://github.com/codex-team/editor.js/releases

**Xonomy**

- Repository, MIT, schema-driven XML editor. https://github.com/michmech/xonomy
- Newest commit returned for `master`, 24 April 2022. https://github.com/michmech/xonomy/commits/master
- Michal Boleslav Měchura, *Building XML Editing Applications with Xonomy*, last updated 3 April 2018, version 3.5.0. Namespaces, mixed content, one editor per page, MIT. https://www.lexiconista.com/pdf/xonomy.pdf

**Texture and Fidus Writer**

- Texture README: Dar format, JATS Archiving green 1.1, MIT. https://github.com/substance/texture
- Texture release `v2.3`, pre-release, published 2019-04-12. https://github.com/substance/texture/releases
- Fidus Writer README and AGPL-3.0 `LICENSE`. https://github.com/fiduswriter/fiduswriter
- Tags `v4.1.17` (published 2026-08-08) and `v5.0.0-alpha3` (published 2026-10-20). https://github.com/fiduswriter/fiduswriter/releases

**CodeMirror**

- `@codemirror/lang-xml` README and API (`ElementSpec`, `AttrSpec`), MIT, version 6.1.0. https://github.com/codemirror/lang-xml and https://www.npmjs.com/package/@codemirror/lang-xml
- npm time: 6.1.0 published 2024-03-06; package `modified` 2026-04-13.
- Forgejo project page. https://code.haverbeke.berlin/codemirror/lang-xml
- Marijn Haverbeke, CodeMirror forum, migration completed 15 April 2026. https://discuss.codemirror.net/t/codemirrors-migration-to-forgejo/9706
- npm `@codemirror/state` 6.7.6, registry `modified` 2026-09-22. https://www.npmjs.com/package/@codemirror/state

**Dioxus**

- Web guide, 0.7, including `document::eval`. The page does not state a last-updated date. Fetched 24 November 2026. https://dioxuslabs.com/learn/0.7/guides/platforms/web/
- Escape hatches: `eval`, `web-sys`, `getElementById`. Same fetch. https://dioxuslabs.com/learn/0.7/essentials/ui/escape/
- Breaking out of Dioxus. Same fetch. https://dioxuslabs.com/learn/0.7/essentials/advanced/breaking_out/

**Commercial products named only to close them**

- Oxygen XML Web Author EULA. https://www.oxygenxml.com/eula_webauthor.html
- Fonto EULA, May 2019 PDF linked from the product site. https://www.fontoxml.com/wp-content/uploads/Fonto-EULA-May-2019.pdf
- Xeditor product page. https://www.fabasoft.com/en/xeditor-online-xml-editor

## Not established by a primary source in this pass

No editor was loaded with `fixtures/hello.xml`, so this note does not claim a round-trip of `psp:rid`, `psp:tid`, `xml:id`, or `xlink:href` through Tiptap, ProseMirror, Lexical, or any other candidate. The schema rules above say undeclared attributes are dropped. They do not prove that a declared attribute survives a browser's HTML parser, an XML parser, and a custom serializer unchanged.

The Forgejo `LICENSE` file for `prosemirror-model` was not read. The host answered with an Anubis check. The MIT claim rests on the npm `license` field and on the MIT text in the archived GitHub `LICENSE`.

The Dioxus 0.7 guides show `eval` and `web-sys`. They do not say what a later render does to DOM nodes a JavaScript editor inserted, how large a script `eval` will accept, or how to load `@tiptap/core` without a bundler step beyond the CDN example in Tiptap's vanilla guide. Those are the island's real risks, and they are untested here.

Download counts were ignored. Star counts were ignored.

Tiptap's Conversion REST API is described on the output guide. Its terms were not opened. Markdown support inside `@tiptap/static-renderer` was not given its own license check beyond the core package's MIT.

Whether a browser `DOMParser` in XML mode feeds ProseMirror's `namespace` rule a namespace URI, or an HTML parse drops the namespace first, was not tested. The manual documents the rule. It does not document DocBook.

`prosemirror-tables` is a separate module (GitHub repository not archived, pushed 18 June 2026). This pass did not read its schema and does not claim it emits DocBook-namespace table elements.

CKEditor's `DataProcessor` interface can target a non-HTML format, and the docs recommend HTML. No XML processor and no DocBook example were found in the pages read. TinyMCE's content API was read for HTML. A custom XML format was not found.

`slate-dom`'s README was not read, so this note does not say it replaces `slate-react`. Slate's data-model pages beyond the repository README and the introduction were not re-fetched; the introduction's "Last updated 4 years ago" is why.

Xonomy's manual is the 2018 PDF. Behavior of the 24 April 2022 tree against DocBook 5.2 was not checked. Texture's GitHub `pushed_at` was 7 April 2026, and the newest commit the commits API returned for the default branch is 9 August 2019. This pass did not explain that gap. Substance's library repository was not reviewed as an editor. Wax (the editor named in the 2022 JATS-Con paper on Kotahi) had no repository and license opened here, so it is not a candidate. Fidus Writer's JATS export path was not read; the AGPL grant and the release tags were.

Xeditor's product page does not say "proprietary" in those words. Absence of an open-source grant on that page is the observation. A separate license PDF was not found.

No bundle size and no startup cost on a WebAssembly page were measured. A writer for the article title, the section title, and `para` exists in `crates/editor/src/document.rs`. It does not yet write the rest of the profile, and save does not run RELAX NG.
