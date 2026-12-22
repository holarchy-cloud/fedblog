// One TipTap document for the article body: a sequence of sections.
// Each section is a title followed by paragraphs. Enter splits a paragraph.
// Rebuild the bundle from this directory:
//   npm install
//   npx esbuild article-body.js --bundle --format=iife --target=es2020 --banner:js="/* @tiptap/core 3.35.0 and ProseMirror, MIT */" --outfile=../assets/article-body.js --minify

import { Editor, Node } from "@tiptap/core";
import Document from "@tiptap/extension-document";
import { Paragraph as ParagraphBase } from "@tiptap/extension-paragraph";
import Placeholder from "@tiptap/extension-placeholder";
import Text from "@tiptap/extension-text";
import { TextSelection } from "@tiptap/pm/state";

const ArticleDocument = Document.extend({
  content: "section+",
});

const SectionTitle = Node.create({
  name: "sectionTitle",
  content: "text*",
  defining: true,
  priority: 1000,

  parseHTML() {
    return [{ tag: "h2" }];
  },

  renderHTML() {
    return ["h2", { class: "section-title" }, 0];
  },

  addKeyboardShortcuts() {
    return {
      Enter: () =>
        this.editor.commands.command(({ state, dispatch }) => {
          const { $from } = state.selection;
          if ($from.parent.type.name !== "sectionTitle") {
            return false;
          }
          const afterTitle = $from.after();
          if (dispatch) {
            const selection = TextSelection.near(state.doc.resolve(afterTitle));
            dispatch(state.tr.setSelection(selection).scrollIntoView());
          }
          return true;
        }),
      "Mod-Enter": () => false,
      Delete: () =>
        this.editor.commands.command(({ state }) => {
          const { $from, empty } = state.selection;
          return (
            empty &&
            $from.parent.type.name === "sectionTitle" &&
            $from.parentOffset === $from.parent.content.size
          );
        }),
    };
  },
});

const Paragraph = ParagraphBase.extend({
  addKeyboardShortcuts() {
    return {
      Backspace: () =>
        this.editor.commands.command(({ state }) => {
          const { $from, empty } = state.selection;
          if (!empty || $from.parentOffset !== 0 || $from.parent.type.name !== "paragraph") {
            return false;
          }
          const section = $from.node(-1);
          return section.type.name === "section" && $from.index(-1) === 1;
        }),
    };
  },
});

const Section = Node.create({
  name: "section",
  content: "sectionTitle paragraph+",
  defining: true,
  isolating: true,

  parseHTML() {
    return [{ tag: "section" }];
  },

  renderHTML() {
    return ["section", 0];
  },
});

function paragraphNode(text) {
  if (text.length === 0) {
    return { type: "paragraph" };
  }
  return {
    type: "paragraph",
    content: [{ type: "text", text }],
  };
}

function titleNode(title) {
  if (!title) {
    return { type: "sectionTitle" };
  }
  return {
    type: "sectionTitle",
    content: [{ type: "text", text: title }],
  };
}

function sectionNode(section) {
  const paragraphs = section.paragraphs.length === 0 ? [""] : section.paragraphs;
  return {
    type: "section",
    content: [titleNode(section.title), ...paragraphs.map(paragraphNode)],
  };
}

function readText(node, label) {
  let text = "";
  for (const child of node.content ?? []) {
    if (child.type !== "text" || typeof child.text !== "string") {
      throw new Error(`${label} contains non-text`);
    }
    text += child.text;
  }
  return text;
}

function readSection(node) {
  if (node.type !== "section") {
    throw new Error(`document contains ${node.type}`);
  }
  const children = node.content ?? [];
  const title = children[0];
  if (!title || title.type !== "sectionTitle") {
    throw new Error("section has no title");
  }
  const paragraphs = children.slice(1);
  if (paragraphs.some((child) => child.type !== "paragraph")) {
    throw new Error("section contains a block that is not a paragraph");
  }
  return {
    title: readText(title, "section title"),
    paragraphs: paragraphs.map((paragraph) => readText(paragraph, "paragraph")),
  };
}

const articleBody = {
  editor: null,
  pending: null,

  mount(host) {
    if (this.editor && this.editor.view.dom.isConnected) {
      return;
    }
    let content = this.pending;
    if (this.editor) {
      if (!content) {
        content = this.editor.getJSON();
      }
      this.editor.destroy();
      this.editor = null;
    }
    this.editor = new Editor({
      element: host,
      extensions: [
        ArticleDocument,
        Section,
        SectionTitle,
        Paragraph,
        Text,
        Placeholder.configure({
          placeholder: ({ node }) =>
            node.type.name === "sectionTitle" ? "Section title" : "",
          includeChildren: true,
          showOnlyCurrent: false,
        }),
      ],
      content: content ?? { type: "doc", content: [sectionNode({ title: "", paragraphs: [""] })] },
      autofocus: false,
      editorProps: {
        attributes: {
          "aria-label": "Article body",
        },
      },
    });
    this.pending = null;
  },

  setSections(sections) {
    const content = {
      type: "doc",
      content: (sections.length === 0
        ? [{ title: "", paragraphs: [""] }]
        : sections
      ).map(sectionNode),
    };
    const host = document.getElementById("article-body");
    if (this.editor && this.editor.view.dom.isConnected) {
      this.editor.commands.setContent(content, { emitUpdate: false });
      this.pending = null;
      return;
    }
    this.pending = content;
    if (host) {
      this.mount(host);
    }
  },

  getSections() {
    if (!this.editor || !this.editor.view.dom.isConnected) {
      throw new Error("section editor is not mounted");
    }
    return (this.editor.getJSON().content ?? []).map(readSection);
  },

  addSection() {
    if (!this.editor || !this.editor.view.dom.isConnected) {
      throw new Error("section editor is not mounted");
    }
    const insertAt = this.editor.state.doc.content.size;
    this.editor.commands.insertContentAt(insertAt, sectionNode({ title: "", paragraphs: [""] }));
    this.editor.commands.setTextSelection(insertAt + 2);
    this.editor.commands.focus();
  },
};

window.ArticleBody = articleBody;
