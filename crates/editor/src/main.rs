use dioxus::prelude::*;
use editor::{parse_article, write_article, Article, Section};
use serde::{Deserialize, Serialize};

const EDITOR_CSS: Asset = asset!("/assets/editor.css");
const EDITOR_JS: Asset = asset!("/assets/article-body.js");

fn main() {
    dioxus::launch(app);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Article,
    Raw,
}

fn app() -> Element {
    let mut xml = use_signal(String::new);
    let mut title = use_signal(String::new);
    let tab = use_signal(|| Tab::Article);
    let status = use_signal(|| "Loading".to_string());

    use_effect(move || {
        spawn(async move {
            load_into(xml, title, status).await;
        });
    });

    rsx! {
        document::Stylesheet { href: EDITOR_CSS }
        document::Script { src: EDITOR_JS }
        main {
            p { id: "status", "{status}" }
            div {
                button {
                    r#type: "button",
                    aria_pressed: "{tab() == Tab::Article}",
                    onclick: move |_| show_article(xml, title, tab, status),
                    "Article"
                }
                button {
                    r#type: "button",
                    aria_pressed: "{tab() == Tab::Raw}",
                    onclick: move |_| show_raw(xml, title, tab, status),
                    "Raw"
                }
            }
            div {
                button {
                    id: "load",
                    r#type: "button",
                    onclick: move |_| {
                        spawn(async move {
                            load_into(xml, title, status).await;
                        });
                    },
                    "Load"
                }
                button {
                    id: "save",
                    r#type: "button",
                    onclick: move |_| save(xml, title, tab, status),
                    "Save"
                }
            }
            div { hidden: tab() != Tab::Article,
                label { r#for: "article-title", "Document title" }
                input {
                    id: "article-title",
                    r#type: "text",
                    value: "{title}",
                    oninput: move |event| title.set(event.value()),
                }
                p { "Enter adds a paragraph." }
                div { id: "article-body" }
                button {
                    id: "add-section",
                    r#type: "button",
                    onclick: move |_| add_section(status),
                    "Add section"
                }
            }
            textarea {
                id: "raw-xml",
                hidden: tab() != Tab::Raw,
                rows: "24",
                value: "{xml}",
                oninput: move |event| xml.set(event.value()),
            }
        }
    }
}

fn add_section(mut status: Signal<String>) {
    spawn(async move {
        if let Err(error) = insert_section().await {
            status.set(error);
        }
    });
}

fn show_article(
    xml: Signal<String>,
    mut title: Signal<String>,
    mut tab: Signal<Tab>,
    mut status: Signal<String>,
) {
    if tab() == Tab::Article {
        return;
    }
    match parse_article(&xml()) {
        Ok(article) => {
            title.set(article.title.clone());
            tab.set(Tab::Article);
            status.set("Loaded".to_string());
            spawn(async move {
                if let Err(error) = set_sections(&article.sections).await {
                    status.set(error);
                }
            });
        }
        Err(error) => status.set(error),
    }
}

fn show_raw(
    mut xml: Signal<String>,
    title: Signal<String>,
    mut tab: Signal<Tab>,
    mut status: Signal<String>,
) {
    if tab() == Tab::Raw {
        return;
    }
    spawn(async move {
        match article_from(title()).await {
            Ok(article) => {
                xml.set(write_article(&article));
                tab.set(Tab::Raw);
                status.set("Loaded".to_string());
            }
            Err(error) => status.set(error),
        }
    });
}

fn save(
    mut xml: Signal<String>,
    title: Signal<String>,
    tab: Signal<Tab>,
    mut status: Signal<String>,
) {
    spawn(async move {
        let body = if tab() == Tab::Article {
            match article_from(title()).await {
                Ok(article) => {
                    let body = write_article(&article);
                    xml.set(body.clone());
                    body
                }
                Err(error) => {
                    status.set(error);
                    return;
                }
            }
        } else {
            xml()
        };
        save_from(body, status).await;
    });
}

async fn article_from(title: String) -> Result<Article, String> {
    let sections = get_sections()
        .await?
        .into_iter()
        .map(|section| Section {
            title: section.title,
            paragraphs: section.paragraphs,
        })
        .collect();
    Ok(Article { title, sections })
}

fn document_url() -> String {
    let location = web_sys::window().expect("window").location();
    let protocol = location.protocol().unwrap_or_else(|_| "http:".to_string());
    let hostname = location
        .hostname()
        .unwrap_or_else(|_| "127.0.0.1".to_string());
    format!("{protocol}//{hostname}:3000/api/pages/hello")
}

async fn load_into(mut xml: Signal<String>, mut title: Signal<String>, mut status: Signal<String>) {
    status.set("Loading".to_string());
    let text = match fetch_document().await {
        Ok(text) => text,
        Err(error) => {
            status.set(format!("Load failed: {error}"));
            return;
        }
    };
    xml.set(text.clone());
    match parse_article(&text) {
        Ok(article) => {
            title.set(article.title.clone());
            if let Err(error) = set_sections(&article.sections).await {
                status.set(error);
                return;
            }
            status.set("Loaded".to_string());
        }
        Err(error) => status.set(format!("Load failed: {error}")),
    }
}

async fn save_from(body: String, mut status: Signal<String>) {
    status.set("Saving".to_string());
    match store_document(body).await {
        Ok(()) => status.set("Saved".to_string()),
        Err(error) => status.set(format!("Save failed: {error}")),
    }
}

async fn fetch_document() -> Result<String, String> {
    let response = reqwest::get(document_url())
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    let text = response.text().await.map_err(|error| error.to_string())?;
    if status.is_success() {
        Ok(text)
    } else {
        Err(format!("{status}: {text}"))
    }
}

async fn store_document(body: String) -> Result<(), String> {
    let response = reqwest::Client::new()
        .put(document_url())
        .header("content-type", "application/xml")
        .body(body)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    let text = response.text().await.map_err(|error| error.to_string())?;
    if status.is_success() {
        Ok(())
    } else {
        Err(format!("{status}: {text}"))
    }
}

#[derive(Serialize, Deserialize)]
struct SectionPayload {
    title: String,
    paragraphs: Vec<String>,
}

const SET_SECTIONS: &str = r#"
const sections = await dioxus.recv();
let ready = false;
for (let attempt = 0; attempt < 100; attempt++) {
    if (window.ArticleBody && document.getElementById("article-body")) {
        ready = true;
        break;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
}
if (!ready) {
    dioxus.send("section editor failed to load");
} else {
    try {
        window.ArticleBody.setSections(sections);
        dioxus.send(null);
    } catch (error) {
        dioxus.send(String(error && error.message || error));
    }
}
"#;

const GET_SECTIONS: &str = r#"
try {
    if (!window.ArticleBody) {
        throw new Error("section editor failed to load");
    }
    dioxus.send({ error: null, sections: window.ArticleBody.getSections() });
} catch (error) {
    dioxus.send({ error: String(error && error.message || error), sections: [] });
}
"#;

const ADD_SECTION: &str = r#"
try {
    if (!window.ArticleBody) {
        throw new Error("section editor failed to load");
    }
    window.ArticleBody.addSection();
    dioxus.send(null);
} catch (error) {
    dioxus.send(String(error && error.message || error));
}
"#;

async fn set_sections(sections: &[Section]) -> Result<(), String> {
    let payloads: Vec<SectionPayload> = sections
        .iter()
        .map(|section| SectionPayload {
            title: section.title.clone(),
            paragraphs: section.paragraphs.clone(),
        })
        .collect();
    let mut eval = document::eval(SET_SECTIONS);
    eval.send(&payloads)
        .map_err(|error| format!("{error:?}"))?;
    match eval.recv::<Option<String>>().await {
        Ok(None) => Ok(()),
        Ok(Some(error)) => Err(error),
        Err(error) => Err(format!("{error:?}")),
    }
}

async fn insert_section() -> Result<(), String> {
    let mut eval = document::eval(ADD_SECTION);
    match eval.recv::<Option<String>>().await {
        Ok(None) => Ok(()),
        Ok(Some(error)) => Err(error),
        Err(error) => Err(format!("{error:?}")),
    }
}

#[derive(Deserialize)]
struct SectionsReply {
    error: Option<String>,
    sections: Vec<SectionPayload>,
}

async fn get_sections() -> Result<Vec<SectionPayload>, String> {
    let mut eval = document::eval(GET_SECTIONS);
    match eval.recv::<SectionsReply>().await {
        Ok(reply) => match reply.error {
            Some(error) => Err(error),
            None => Ok(reply.sections),
        },
        Err(error) => Err(format!("{error:?}")),
    }
}
