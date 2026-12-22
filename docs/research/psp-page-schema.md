# PSP Page schema: DITA, DocBook, and XHTML

Use a **constrained profile of OASIS DocBook 5.2 `article`**, not full DocBook and not a new vocabulary. The root stays `article` in the DocBook namespace `http://docbook.org/ns/docbook`. Keep the small set of constructs a page actually needs (sections, paragraphs, lists, one table model, figures, quotations, links, media, a thin bibliography). Leave the book, assembly, and technical-synopsis machinery out. Attach PSP `rid` and `tid` as attributes in a PSP namespace: the normative RELAX NG grammar already allows any attribute in another explicit namespace on common elements, so those attributes do not fork the content vocabulary. Do not adopt DITA, Lightweight DITA, or XHTML wholesale. DITA's unit is the topic, not the page, and neither DITA 2.0 nor Lightweight DITA is an OASIS Standard. XHTML 1.1 is a superseded Recommendation without `section` or `figure`, and the XML serialization of HTML has no grammar BaseX can validate.

## Recommendation in practice

Pin the profile to **The DocBook Schema Version 5.2**, OASIS Standard, 06 February 2024. The normative definition is the RELAX NG grammar plus Schematron assertions distributed with that standard. The grammar file in the OASIS package still carries the header comment "DocBook V5.2CR5"; treat the package URL, not that comment, as the version.

**Root and namespace.** One root: `article`, default namespace `http://docbook.org/ns/docbook`, with `version="5.2"`. The published grammar's Schematron asserts that a root `article` has `version`. Make `version` required in the profile's own RELAX NG so BaseX's RELAX NG check enforces it. Do not use `book`, `set`, `part`, `chapter`, DocBook `topic`, or `assembly` as the page. Those exist for books and for topic assembly; a page is one article.

**Constructs to keep.**

| Job | DocBook elements to allow |
| --- | --- |
| Headings and sections | `title` as a direct child of `article`; recursive `section` with its own `title` |
| Paragraphs | `para` |
| Lists | `itemizedlist`, `orderedlist`, `variablelist`, with `listitem`, `varlistentry`, and `term` |
| Tables | The HTML-style table only: `table`, `caption`, `col`, `colgroup`, `thead`, `tfoot`, `tbody`, `tr`, `th`, `td`. These local names are in the **DocBook** namespace, not the HTML namespace |
| Figures and media | `figure` and `title`; `mediaobject` with `imageobject`/`imagedata`, `videoobject`/`videodata`, and `audioobject`/`audiodata`; `inlinemediaobject` for inline media |
| Quotations | `blockquote` with optional `attribution`; inline `quote` |
| Links | `link` and `xref` (`linkend` for an internal target, `xlink:href` for an external URI); `anchor` when a target needs a point that is not an element |
| References | `biblioref`, plus `bibliography` and `bibliomixed` when the page carries its own reference list |
| Inline emphasis | `emphasis`, `phrase`, `code`, `literal`, `footnote` |
| Annotation | `annotation`, pointed at by the existing `annotations` attribute, when the note is prose about a span of the page |

The grammar also defines a second `table`, the CALS model (`tgroup`, `colspec`, `row`, `entry`). Allow only one. Two models for the same element name are a standing source of invalid agent output.

**Machinery to leave out.** Do not author `info` (publishing metadata, revision history, bibliography-of-the-document). Do not author effectivity attributes (`arch`, `audience`, `condition`, `conformance`, `os`, `revision`, `security`, `userlevel`, `vendor`, `wordsize`, `outputformat`), transclusion attributes (`trans:idfixup`, `trans:linkscope`, `trans:suffix`), or the RDFa-lite attributes (`vocab`, `typeof`, `property`, `resource`, `prefix`). Those are legal on DocBook common attributes and would smuggle profiling, transclusion policy, or graph edges into the page. PSP already owns relationships. Do not author the synopsis family (`cmdsynopsis`, `funcsynopsis`, `classsynopsis`, and the 5.2 additions such as `enumsynopsis`), `refentry`, indexes, or `qandaset`. Do not use the assembly schema. XInclude is optional and lives in the separate `docbookxi` grammar; a single page does not need it. If a later composition step pulls one page into another, resolve `xi:include` and validate the result against the profile.

**PSP `rid` and `tid`.** Put them in a namespace that is not DocBook, XML, XLink, or `http://docbook.org/ns/transclusion`. The normative pattern is `attribute * - (db:* | xml:* | xlink:* | trans:* | local:*) { text }`, included from common attributes. Suggested names: `psp:rid` on the root, `psp:tid` on the root and on every element PSP addresses. The root `tid` is `0`. Do not store that address in `xml:id`. The grammar types `xml:id` as `xsd:ID`, and the xml:id Recommendation requires an NCName. HTML's `id` explicitly may be a string of digits; DocBook does not use that rule. Keep `xml:id` only where a DocBook `linkend` needs a target, and use an NCName such as `t2` for that target. A link to another PSP object is an `xlink:href` whose URI Axonn already defines; do not invent a DocBook linking element for `rid:tid`.

**Validation.** Validate with BaseX `validate:rng($page, $profile)`. RELAX NG is available when Jing is on the classpath; full BaseX distributions bundle Jing. `validate:xsd` is the wrong function: DocBook 5.2 does not ship a normative W3C XML Schema. The OASIS artifacts are RELAX NG, Schematron, and NVDL. BaseX does not run Schematron inside `validate:rng`; its documentation points at a separate Schematron module. Fold any assertion the profile cares about (required `version`, one table model, required `psp:tid` on the root) into the RELAX NG so the built-in check is enough. A document that passes the profile also passes the stock `docbook.rng` grammar, because the profile only removes optional constructs and the foreign attributes are already legal. That second check is worth keeping.

**Transformation.** The implementation is the DocBook XSLT 1.0 stylesheets, not the OASIS standard. Their README gives the canonical base `https://cdn.docbook.org/release/xsl/current/` and these entry points:

- HTML and XHTML, including XHTML 1.1 and XHTML5 stylesheets that mirror the HTML entry points (`docbook.xsl`, `chunk.xsl`). Use the XHTML5 stylesheets for HTML5.
- `fo/docbook.xsl` emits XSL-FO. The stylesheets do not render PDF; an FO formatter is a separate program.
- `epub3/docbook.xsl` builds EPUB 3 from the XHTML5 layer. `epub/docbook.xsl` is the older EPUB 2 path.

There is no DOCX stylesheet in that distribution. `roundtrip/` targets WordML and similar word-processor XML, which is not OOXML. HTML5 or XSL-FO is the realistic intermediate; a DOCX converter would be another implementation, chosen later.

**Sketch, not a quotation from any spec.** The `urn:example:psp` namespace is a placeholder.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<article xmlns="http://docbook.org/ns/docbook"
         xmlns:psp="urn:example:psp"
         xmlns:xlink="http://www.w3.org/1999/xlink"
         version="5.2"
         psp:rid="page.widgets"
         psp:tid="0">
  <title>Widgets</title>
  <para psp:tid="1">
    A widget is defined in <link linkend="t2">the next section</link>.
  </para>
  <section xml:id="t2" psp:tid="2">
    <title>Definition</title>
    <para psp:tid="3">A widget fits in a pocket.</para>
  </section>
</article>
```

## Why this over the alternatives

| Criterion | DocBook 5.2 article profile | DITA 1.3 base | HTML, XML syntax |
| --- | --- | --- | --- |
| 1. Semantics beyond presentation | Document objects: `section`, `para`, `figure`, `blockquote`, citation | Strong, but the object is a topic with `title`, `prolog`, `body`, `related-links` | `section`, `figure`, `blockquote` exist; the model is also a browser application (`script`, forms, `canvas`) |
| 2. Complexity versus a page | Profile is a few dozen elements. Full DocBook is 390 local names | Base edition is 189 element types, plus maps, keys, and specialization | Familiar, and much larger than a page. No way to make "only these elements" normative |
| 3. Extensibility for `rid` / `tid` | Foreign attributes are in the normative grammar | Elements are in no namespace. Attributes other than `ditaarch:DITAArchVersion` and XML attributes are in no namespace. Foreign markup belongs inside `foreign` or `unknown` | No grammar accepts `psp:tid`. Spec-defined attributes are in no namespace |
| 4. Tooling | `validate:rng` with bundled Jing. DocBook XSL for HTML, FO, EPUB | Normative RNG, plus DTD and XSD. DITA-OT 4.4.2 publishes DITA 1.3 to HTML5 and PDF | No DTD and no schema. BaseX bundles Validator.nu and TagSoup for HTML parsing, not for schema validation |
| 5. Agent ergonomics | One namespace, no `@class`, no domains. The profile is the allow-list | Every element must carry `@class`. Root must carry `@domains` and `ditaarch:DITAArchVersion`. Body `@id` is an NMTOKEN, unique per topic | Easiest vocabulary to generate. XML well-formedness is easy to get wrong, and nothing rejects a stray `script` or a missing `psp:tid` |
| 6. Publishing | XHTML5, XSL-FO, EPUB 3 from the DocBook XSL stylesheets. PDF needs an FO formatter. No DOCX stylesheet | DITA-OT core: HTML5, XHTML, PDF via XSL-FO (Apache FOP included). EPUB and DOCX are not in that core list | HTML5 is the identity transform. PDF, DOCX, and EPUB are outside the HTML specification |
| 7. Longevity | OASIS Standard, frozen. The DocBook TC closed on 13 September 2024 | OASIS Standard incorporating Approved Errata, frozen at 1.3. The TC is active; 2.0 is not a standard | Living standard. The XML syntax is, by the spec's own words, essentially unmaintained |
| 8. Composition | `link` / `xref` required for cross-references. XInclude and assembly exist and are optional; the profile does not require them | Maps, keys, and conref are the architecture. A single topic may be published alone; reuse of a phrase still goes through conref or keyref | `a` and `id`. No transclusion element |
| 9. Grammar BaseX can run | Normative RELAX NG. `validate:rng` | Normative RELAX NG if DTD, RNG, and XSD disagree. XSD `redefine` cannot constrain some content models | "This specification does not define a public or system identifier, nor provide a formal DTD." |

The deciding point is criterion 9 together with criterion 3. PSP needs a grammar BaseX can execute, and it needs `psp:rid` and `psp:tid` on content elements without taking over the vocabulary. DocBook 5.2 is the only one of the three where both are true of the published standard. DITA can be validated, and it is the stronger publishing toolchain, but a conforming DITA document is a topic: `@class` on every element, `@id` unique only inside that topic, and no namespaced attributes on DITA elements. HTML is the vocabulary an agent will emit most reliably, and its `id` may be the digit `0`, but it supplies no schema, and the specification describes the XML syntax as unmaintained. That is a storage problem, separate from HTML's decline as a hand-authoring format.

Full DocBook fails criterion 2. The profile exists so that compliance does not import 390 elements, two table models, and effectivity attributes. Simplified DocBook is a community subset with the same goal and is not this profile: the DocBook site says it was not a Technical Committee product.

## DITA

**Status and version.** The current OASIS Standard is Darwin Information Typing Architecture (DITA) Version 1.3. OASIS records approval on 17 December 2015. Approved Errata 02 was approved on 29 June 2018. The incorporated Base Edition is dated 19 June 2018: *Darwin Information Typing Architecture (DITA) Version 1.3 Part 1: Base Edition Plus Errata 02*. It comes in three editions. The base edition is topic, map, and subject-scheme map. The technical-content edition adds concept, task, reference, and related specializations. The all-inclusive edition adds learning and training.

DITA 2.0 is not an OASIS Standard. The TC's published technical-work list stops at 1.3 Errata 02. The OASIS-hosted draft retrieved for this note is *Darwin Information Typing Architecture (DITA) Version 2.0*, Working Draft 12, 29 August 2020. A search of `docs.oasis-open.org` for a later v2.0 stage returned nothing. TC minutes from 2026 show the committee still reviewing 2.0 material; a July 2026 note describes a GitHub tag as a milestone, not an approval. Do not store pages against 2.0.

Lightweight DITA is not a standard. *Lightweight DITA: An Introduction Version 1.0* is OASIS Committee Note 02. The note's own citation date is 30 October 2018; the OASIS announcement dates the TC approval vote 30 December 2018. The note says it is a work in progress and that details might change before any standard. It describes XDITA as an XML subset of DITA, HDITA as HTML5, and MDITA as Markdown, and it says LwDITA is intended to be a conforming subset of DITA 1.3, not a replacement. It states that the DITA 1.3 base edition has three document types and 189 element types, and that the note's design has two document types and 48 element types. The Lightweight DITA subcommittee was still meeting in 2026; its 02 March 2026 minutes list the next steps as finish review, send to the DITA TC, send to OASIS, then release. XDITA remains a topic-and-map design.

**Content model.** A topic is the basic unit. Every topic has a required `@id` and a `title`. Optional parts are alternate titles, `shortdesc` or `abstract`, `prolog`, `body`, `related-links`, and nested topics. The body holds sections, paragraphs, lists, figures, tables, and phrases. The generic `topic` is the base type; concept, task, and reference are specializations and are not in the base edition. The specification says typed topics should be used where they match, and that the generic topic is for authors who are not using information typing.

**Addressing and composition.** `@id` values are XML name tokens. On `topic` and `map`, `@id` is an XML ID and unique in the document. On elements inside a topic, `@id` is an NMTOKEN and is required to be unique only within that topic, so the same token may recur in another topic of the same file. A link to a non-topic element uses `topicId/elementId`. Direct addresses use `@href`; indirect addresses use keys and `@keyref`. `@conref` pulls or, with `@conaction`, pushes content. None of this is required on a topic that stands alone: the specification says a topic may be published individually. Maps, keys, and conref are still the reuse architecture, and they duplicate work PSP already does with `rid:tid` and relationships.

**Extensibility.** "DITA elements are never in a namespace. Only the `@DITAArchVersion` attribute is in a DITA-defined namespace. All other attributes, except for those defined by the XML standard, are in no namespace." That namespace is `http://dita.oasis-open.org/architecture/2005/`. Every DITA element except the `dita` root of a ditabase must declare `@class`. The root topic or map must declare `@domains` and `@DITAArchVersion`. Authors are told not to set `@class`; the grammar defaults it. A document is not safely usable without that grammar until a normalization step writes the architectural attributes out. Foreign vocabularies are incorporated by specializing `foreign` or `unknown`, or by placing them inside those elements. `foreign` is for non-DITA content such as MathML or SVG, not for a namespaced attribute on `p` or `section`.

**Schema artifacts.** DTD, RELAX NG, and W3C XML Schema are all distributed. "The RELAX NG grammars are normative if there is a discrepancy." XSD specializations use `xs:redefine`, which cannot directly constrain sequence groups, so some OASIS XSD content models were never refactored to be constrainable. BaseX can run the RNG with `validate:rng` or the XSD with `validate:xsd`. The RNG is the one to trust.

**Tooling.** The DITA Open Toolkit is an implementation, governed separately from OASIS. Release 4.4.2, the current download named on the project site, supports OASIS DITA 1.0 through 1.3. Out of the box it produces HTML5 and XHTML, PDF by generating XSL-FO and running Apache FOP (included) or a commercial FO formatter, Markdown, normalized DITA, Eclipse Help, and HTML Help. From release 3.0 it also accepts the authoring formats proposed for Lightweight DITA. EPUB and DOCX are not in that core list; further formats come from its plugin registry.

**Fitness.** DITA is a real document architecture with a normative grammar and a working publisher. It is the wrong shape for a PSP page. The topic wrapper, the per-topic identifier scope, the mandatory architectural attributes, and the ban on namespaced attributes fight both `tid="0"` and "intelligible without Axonn." Adopting it in order to reach DITA-OT would import that architecture permanently. LwDITA does not remove it, and it is not a finished standard.

## DocBook

**Status and version.** *The DocBook Schema Version 5.2*, edited by Robert Stayton, 06 February 2024, OASIS Standard. OASIS announced publication on 13 February 2024. The previous OASIS Standard in the line is Version 5.1, 22 November 2016. The DocBook Technical Committee closed on 13 September 2024. "Stable" here means a frozen OASIS Standard, not an active committee. The community site continues to publish schemas, including a 5.2.1 tree dated 19 March 2026 on `cdn.docbook.org`. Those later files are not the OASIS Standard. Pin the profile to the 06 February 2024 grammar.

DocBook describes itself as "a general purpose XML schema particularly well suited to books and papers about computer hardware and software (though it is by no means limited to these applications)." From 5.0 onward the normative form is RELAX NG with Schematron. A conformant document must be valid against both. The reference documentation, *DocBook 5.2: The Definitive Guide*, is listed as a normative reference; further constraints there are "should," not "must."

**Content model.** The grammar's start pattern allows many roots (`set`, `book`, divisions, components, `section`, `para`, and others). For a page, restrict start to `article`. An `article` is "a general-purpose container for articles." Its title may be a direct child or may sit inside `info`. The body may be paragraphs, lists, admonitions, figures, tables, `mediaobject`, `blockquote`, verbatim elements, recursive `section`, or the numbered `sect1` hierarchy, followed by optional back matter. The Definitive Guide calls `section` "a recursive section," `blockquote` "a quotation set off from the main text," and `quote` "an inline quotation." `mediaobject` is "a displayed media object (video, audio, image, etc.)." There are two `table` elements in the DocBook namespace: a CALS table (`tgroup`, `colspec`, `row`, `entry`) and an HTML-style table (`caption`, `col`, `thead`, `tbody`, `tr`, `th`, `td`).

The OASIS specification does not state an element count. The `docbook.rnc` file in the OASIS Standard package contains 417 `element` productions and 390 distinct local names. The Definitive Guide's element reference lists on the order of 400 entries, some of them twice for alternate content models.

**Addressing and composition.** `xml:id` is an `xsd:ID`. `link` and `xref` point at it with `linkend`, or point at a URI with `xlink:href` in the namespace `http://www.w3.org/1999/xlink`. `xref` is empty; processing generates the link text. `olink` is the indirect, out-of-line link and is not needed if PSP resolves cross-object addresses. Since 5.1, DocBook also has a `topic` element and an assembly schema that fills an outline with content from other files. That is optional topic machinery. Each grammar, including assembly, has an XInclude twin (`docbookxi`, `assemblyxi`). The specification says to resolve `xi:include` and then validate against the non-XInclude schema.

**Extensibility.** Common attributes include `db._any_other.attribute`: "Any attribute in any other explicit namespace," excluding the DocBook, XML, XLink, transclusion, and empty namespaces. They also include `xml:id`, `xml:lang`, `xml:base`, `version`, `role`, `annotations`, effectivity attributes, RDFa-lite attributes, and transclusion attributes. The profile should omit the last three groups. `annotation` is an element for a note that applies to other elements. MathML and SVG appear as alternate content of `imagedata`, in their own namespaces. The DocBook namespace is `http://docbook.org/ns/docbook`.

**Schema artifacts.** Normative RELAX NG (XML and compact) and Schematron, plus NVDL, at `https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/` and the sibling `sch/` directory. An informative DTD public identifier is given for systems that still want one: `-//OASIS//DTD DocBook V5.2//EN//XML`. There is no normative XSD in the 5.2 package.

**Tooling.** BaseX `validate:rng` runs this grammar when Jing is on the classpath. Full distributions ship Jing and also use it for NVDL. Schematron is documented as a separate install, not as part of `validate:rng`. The publishing implementation is the DocBook XSLT 1.0 stylesheets. See the transformation list above. They are not maintained by the closed OASIS committee as part of the standard; they are the long-standing stylesheet distribution the standard's informative references already point toward.

**Official subsets that are not this profile.** Simplified DocBook "was a community project; not an official product of the DocBook Technical Committee." Its goals match a page: instances must be legal DocBook, the root is an article, and the subset picks one element from a family (`programlisting`, not `screen`). The current community release is Simplified DocBook 5.2.1, with RELAX NG and Schematron; 5.2 is also published. It is a precedent, not the OASIS profile, and this note does not adopt its element list unexamined. *The DocBook Publishers Schema*, 27 August 2010, is a DocBook TC Committee Specification based on DocBook 5.0 for periodicals, non-technical books, and textbooks. It is an industry variant, not a smaller general page, and it is not 5.2.

**Fitness.** Article-plus-section is a page. The grammar is normative, BaseX can run it, and `psp:tid` fits without a new element vocabulary. The cost is the size of the unprofiled schema and a closed committee. The profile, pinned to the frozen 5.2 grammar, is the mitigation. Documents stay readable as DocBook if Axonn disappears.

## XHTML

Two different languages are in this family. They share the namespace `http://www.w3.org/1999/xhtml` and should not be treated as one format.

### XHTML 1.1, and the line that ended

The last W3C Recommendation in the XHTML 1.x line is *XHTML 1.1 - Module-based XHTML - Second Edition*, 23 November 2010, superseded 27 March 2018. It is "most similar to XHTML 1.0 Strict, built using XHTML Modules." *XHTML 1.0: The Extensible HyperText Markup Language (Second Edition)* is a reformulation of HTML 4 as XML, originally a Recommendation on 26 January 2000, revised 1 August 2002, and likewise superseded 27 March 2018. The framework underneath 1.1 is *XHTML Modularization 1.1 - Second Edition*, Recommendation 29 July 2010; the W3C publication history marks that Recommendation retired on 27 March 2018. The superseded-recommendation banner says new implementations should follow the latest HTML specification.

A strictly conforming XHTML 1.1 document has root `html`, an `xmlns` for `http://www.w3.org/1999/xhtml`, a DOCTYPE whose public identifier is `-//W3C//DTD XHTML 1.1//EN`, and only the facilities the specification marks mandatory. The specification provides both a DTD (Appendix C) and an XML Schema (Appendix D). Those grammars are real, and BaseX could run the DTD with `validate:dtd` or the schema with `validate:xsd`. The vocabulary is HTML 4 Strict: `head`, `body`, `div`, `h1`–`h6`, `p`, lists, `table`, `blockquote`, `a`, `img`, `object`. It has no `section`, `article`, `figure`, or `figcaption`. Those arrived later. A page built from ranked headings and `div` can be stored, and it can be validated. It cannot say "this is a section" except by convention. Strict conformance also leaves no room for `psp:tid` outside the XHTML namespace.

*XHTML 2.0* is a W3C Working Group Note, 16 December 2010. "The XHTML2 Working Group's charter expired before it could complete work on this document." Publication as a Working Group Note "does not imply endorsement by the W3C Membership." It never became a Recommendation. It is the edition that added a structural `section` and a single `h` heading, and it is not a candidate.

### The XML serialization of HTML

The current HTML specification is the WHATWG HTML Living Standard. The copy of the XML-syntax chapter fetched for this note is dated 20 November 2026; the introduction chapter fetched the same day is dated 19 November 2026. That drift is what "living" means. The introduction, in its non-normative history, says that in 2011 the W3C wanted a finished HTML5 while the WHATWG continued a Living Standard, and that in 2019 the two "signed an agreement to collaborate on a single version of HTML going forward: this document." W3C's own HTML page says `https://html.spec.whatwg.org/multipage/` "is the current HTML standard. It obsoletes all other previously-published HTML specifications," and points at the same 2019 agreement. The W3C HTML5 Recommendation of 28 October 2014 was marked superseded on 27 March 2018. There is no separate current W3C HTML Recommendation to implement instead.

The specification defines two concrete syntaxes for one abstract language. The HTML syntax is the one suggested for most authors. The other is XML, used when the resource is served as `application/xhtml+xml`. "The XML syntax for HTML was formerly referred to as 'XHTML', but this specification does not use that term." It then says use of the XML syntax is not recommended, including because "the XML syntax is essentially unmaintained — in that, it's not expected that any further features will ever be added to the XML syntax." It defines no syntax rules beyond XML and Namespaces in XML, and "does not define a public or system identifier, nor provide a formal DTD."

Elements are in `http://www.w3.org/1999/xhtml`. "Except where otherwise stated, all elements defined or mentioned in this specification are in the HTML namespace, and all attributes defined or mentioned in this specification have no namespace." `section` is sectioning content: "a thematic grouping of content, typically with a heading." `id` is a global attribute, unique in the tree, at least one character, no ASCII whitespace, and "IDs can consist of just digits." That last rule would have accepted PSP's `tid` `0`, which `xml:id` does not. Content models are prose categories (flow, phrasing, palpable), not a grammar. Extensibility is "update this specification" or write an extension specification that a community agrees applies. Unknown elements are semantically neutral for user agents. That is a browser rule, not a schema that accepts `psp:tid`.

**Fitness.** As an authoring ecosystem, XHTML 1.x is finished: W3C tells new implementations to follow HTML. That fact does not, by itself, disqualify the XML serialization as a storage format. What disqualifies it here is the missing grammar and the document model. A PSP page would be whatever an agent emitted, checked only for well-formedness, in a vocabulary whose specification is a browser and application platform and whose XML syntax the same specification has stopped extending. A hand-written RELAX NG subset of HTML element names would be a new PSP vocabulary that happens to reuse names. It would not be conforming HTML, and it would not inherit a publisher. The DocBook profile reuses a vocabulary that already has both the grammar and the stylesheets.

BaseX bundles TagSoup and Validator.nu for HTML parsing. Those are parsers, not a validation of the HTML specification.

## Other vocabularies considered

**JATS and BITS.** ANSI/NISO Z39.96-2024, *JATS: Journal Article Tag Suite, version 1.4*, is a real standard. ANSI approved it on 9 October 2024; the NISO publication date on the same page is 31 October 2024, and the tag-suite site says it was approved on 31 October 2024. It is under continuous maintenance. The publishing tag library's `article` content model is `processing-meta?`, `front`, `body?`, `back?`, `floats-group?`, then `sub-article` or `response`. `front` holds `journal-meta` and `article-meta` (journal identifiers, contributors, publication dates, issue, pages). The body markup itself (sections, paragraphs, lists, figures, tables, cross-references) could describe a page. The document cannot: a JATS article is journal interchange, and the required front matter is publishing metadata PSP should not put inside the page. BITS 2.2, published on the same site, is "an XML model for STM books" based on JATS 1.4, with DTD, RELAX NG, and W3C XML Schema. It is a book model. Neither is a better general page than DocBook `article`.

**TEI P5 and TEI Lite.** *TEI P5: Guidelines for Electronic Text Encoding and Interchange*, version 4.12.0, last updated 28 July 2026, is the TEI Consortium's specification. A TEI document groups a required `teiHeader` with one or more `text` (or other resource) elements. Divisions use `div` and `head`, not a separate heading per level. The Consortium publishes TEI Lite as a customization "for simple documents," with ODD, DTD, RELAX NG, and XSD. Lite is a credible schema for transcribed prose. It is a poor PSP page: the header is scholarly metadata, customization goes through ODD, and the guidelines exist to encode existing texts rather than to be a general authoring vocabulary. RELAX NG would validate in BaseX. That is not enough to prefer it.

**Not compared.** S1000D, OOXML, ODF, and Akoma Ntoso were not compared. They are industry or office-package vocabularies (aerospace maintenance, office documents, legislative documents). Nothing in the DITA, DocBook, HTML, JATS, or TEI documents consulted presents one of them as a better general-purpose page than DocBook `article`.

## Sources

Fetched for this note. Status is the document's own status.

**DocBook**

- *The DocBook Schema Version 5.2*. Edited by Robert Stayton. 06 February 2024. OASIS Standard. https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html
- OASIS announcement of that standard, 13 February 2024. https://www.oasis-open.org/2024/02/13/the-docbook-schema-version-5-2-oasis-standard-published/
- Normative RELAX NG, including `docbook.rnc` (header comment still says "DocBook V5.2CR5"). https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc
- *DocBook 5.2: The Definitive Guide*, element reference, including common attributes and the `article` reference. https://tdg.docbook.org/tdg/5.2/ref-elements and https://tdg.docbook.org/tdg/5.2/article
- OASIS DocBook TC page, recording closure on 13 September 2024. https://groups.oasis-open.org/communities/community-home?CommunityKey=890985d3-8fdb-4e02-bca1-018dc8cf385f
- Simplified DocBook, described there as not a Technical Committee product. https://docbook.org/schemas/simplified/
- *The DocBook Publishers Schema*. 27 August 2010. OASIS Committee Specification. https://docs.oasis-open.org/docbook/specs/publishers-1.0-spec.html
- DocBook XSLT 1.0 stylesheets README (implementation). https://raw.githubusercontent.com/docbook/xslt10-stylesheets/master/xsl/README

**DITA**

- OASIS standard page for DITA 1.3, approved 17 December 2015, with Errata 01 and Errata 02 voting history. https://www.oasis-open.org/standard/ditav1-3/
- *Darwin Information Typing Architecture (DITA) Version 1.3 Part 1: Base Edition Plus Errata 02*. 19 June 2018. OASIS Standard incorporating Approved Errata. https://docs.oasis-open.org/dita/dita/v1.3/errata02/os/complete/part1-base/dita-v1.3-errata02-os-part1-base-complete.html
- *Darwin Information Typing Architecture (DITA) Version 1.3 Part 0: Overview Plus Errata 02*. 19 June 2018. https://docs.oasis-open.org/dita/dita/v1.3/errata02/os/complete/part0-overview/dita-v1.3-errata02-os-part0-overview-complete.html
- DITA TC community page, technical work through 1.3 Errata 02 (approved 29 June 2018). https://groups.oasis-open.org/communities/tc-community-home2?CommunityKey=c2c11e3a-c9cd-43d9-840b-018dc7cd5db9
- *Darwin Information Typing Architecture (DITA) Version 2.0*. Working Draft 12. 29 August 2020. Not an OASIS Standard. https://docs.oasis-open.org/dita/dita/v2.0/dita-v2.0.html (latest-version URI printed on the draft; the retrieved artifact is the 29 August 2020 working draft)
- *Lightweight DITA: An Introduction Version 1.0*. Edited by Carlos Evia, Kristen James Eberlein, and Alan Houser. Committee Note 02. Citation date 30 October 2018. https://docs.oasis-open.org/dita/LwDITA/v1.0/cn02/LwDITA-v1.0-cn02.html
- OASIS announcement of that Committee Note, dating the approval vote 30 December 2018. https://www.oasis-open.org/2018/12/06/lightweight-dita-an-introduction-cn02-published-by-dita-tc/
- Lightweight DITA subcommittee minutes, 02 March 2026, on remaining steps before any release. https://groups.oasis-open.org/higherlogic/ws/public/download/73210/lwDITA_SC_minutes_02_March_2026.txt
- DITA Open Toolkit project site, release 4.4.2 (implementation). https://www.dita-ot.org/

**XHTML and HTML**

- *XHTML 1.0: The Extensible HyperText Markup Language (Second Edition)*. W3C Recommendation 26 January 2000, revised 1 August 2002, superseded 27 March 2018. https://www.w3.org/TR/xhtml1/
- *XHTML 1.1 - Module-based XHTML - Second Edition*. W3C Recommendation 23 November 2010, superseded 27 March 2018. https://www.w3.org/TR/xhtml11/ and the conformance section https://www.w3.org/TR/xhtml11/conformance.html
- *XHTML Modularization 1.1 - Second Edition*. W3C Recommendation 29 July 2010. Publication history records retirement on 27 March 2018. https://www.w3.org/standards/history/xhtml-modularization/
- *XHTML 2.0*. W3C Working Group Note 16 December 2010. Not a Recommendation. https://www.w3.org/TR/xhtml2/
- WHATWG *HTML*, Living Standard. Introduction, including the 2019 W3C agreement, fetched as last updated 19 November 2026. https://html.spec.whatwg.org/multipage/introduction.html
- WHATWG *HTML*, "14 The XML syntax," fetched as last updated 20 November 2026. https://html.spec.whatwg.org/multipage/xhtml.html
- WHATWG *HTML*, `section`, global attributes, and `id`. https://html.spec.whatwg.org/multipage/sections.html#the-section-element and https://html.spec.whatwg.org/multipage/dom.html#the-id-attribute
- WHATWG *HTML*, extensibility. https://html.spec.whatwg.org/multipage/infrastructure.html#extensibility
- W3C HTML page stating that the WHATWG living standard is the current HTML standard. https://www.w3.org/html/
- *HTML5*. W3C Recommendation 28 October 2014, superseded 27 March 2018. https://www.w3.org/TR/2018/SPSD-html5-20180327/

**Identifiers**

- *xml:id Version 1.0*. W3C Recommendation 9 September 2005. https://www.w3.org/TR/xml-id/
- *Namespaces in XML 1.0 (Third Edition)*, NCName production. https://www.w3.org/TR/xml-names/#NT-NCName

**JATS, BITS, TEI**

- *ANSI/NISO Z39.96-2024, JATS: Journal Article Tag Suite, version 1.4*. ANSI approval 9 October 2024; NISO publication date 31 October 2024. https://www.niso.org/publications/z3996-2024-jats
- JATS 1.4 tag-suite home, approval date given as 31 October 2024. https://jats.nlm.nih.gov/1.4/
- JATS publishing tag library 1.4, `article`. https://jats.nlm.nih.gov/publishing/tag-library/1.4/element/article.html
- BITS introduction, version 2.2, based on JATS 1.4. https://jats.nlm.nih.gov/extensions/bits/
- TEI Consortium customization page, including TEI Lite. https://www.tei-c.org/guidelines/customization/
- *TEI P5* version 4.12.0, 28 July 2026, chapter 4, Default Text Structure (`teiHeader`, `text`, `div`, `head`). https://www.tei-c.org/release/doc/tei-p5-doc/en/html/DS.html

**BaseX**

- Validation functions, including `validate:xsd`, `validate:rng`, and the note that Schematron is a separate module. https://docs.basex.org/main/Validation_Functions
- Bundled libraries: Jing for RELAX NG and NVDL; TagSoup and Validator.nu for HTML parsing. https://docs.basex.org/main/External_Libraries

**Not established by a primary source in this pass.** No OASIS-hosted DITA 2.0 draft later than Working Draft 12 (29 August 2020) was found, so this note does not claim that draft is the committee's latest editor's copy, only that 2.0 is not an approved standard. Whether Jing, as invoked by `validate:rng`, evaluates Schematron embedded in the DocBook grammar was not verified; the profile should not depend on it. The XML 1.0 `Name` production was not re-fetched; the note therefore does not assert a specific verdict on the token `0` as an NCName, and recommends `psp:tid` instead. Simplified DocBook's element inventory was not enumerated. No DocBook XSL DOCX target was found in the stylesheet README; absence from that README is the claim, not a survey of every third-party converter.
