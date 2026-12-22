const DOCBOOK: &str = "http://docbook.org/ns/docbook";

#[derive(Debug, PartialEq, Eq)]
pub struct Article {
    pub title: String,
    pub sections: Vec<Section>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub paragraphs: Vec<String>,
}

pub fn parse_article(xml: &str) -> Result<Article, String> {
    let document = roxmltree::Document::parse(xml).map_err(|error| error.to_string())?;
    let root = document.root_element();
    if root.tag_name().name() != "article" || root.tag_name().namespace() != Some(DOCBOOK) {
        return Err("root is not a DocBook article".to_string());
    }
    let mut version = None;
    for attribute in root.attributes() {
        if attribute.name() == "version" && attribute.namespace().is_none() {
            version = Some(attribute.value());
        } else {
            return Err(format!("unexpected article attribute {}", attribute.name()));
        }
    }
    if version != Some("5.2") {
        return Err("article version is not 5.2".to_string());
    }

    let mut title = None;
    let mut sections = Vec::new();
    for child in root.children() {
        if child.is_text() {
            if child
                .text()
                .is_some_and(|text| text.chars().any(|character| !character.is_whitespace()))
            {
                return Err("article contains text outside title and section".to_string());
            }
            continue;
        }
        if !child.is_element() {
            continue;
        }
        match child.tag_name().name() {
            "title" if title.is_none() && sections.is_empty() => {
                require_plain(child)?;
                title = Some(direct_text(child)?);
            }
            "section" if title.is_some() => {
                require_plain(child)?;
                sections.push(parse_section(child)?);
            }
            name => return Err(format!("unexpected article child {name}")),
        }
    }
    let title = title.ok_or_else(|| "article has no title".to_string())?;
    if sections.is_empty() {
        return Err("article has no section".to_string());
    }
    Ok(Article { title, sections })
}

pub fn write_article(article: &Article) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<article xmlns=\"http://docbook.org/ns/docbook\" version=\"5.2\">\n  <title>",
    );
    xml.push_str(&escape_text(&article.title));
    xml.push_str("</title>\n");
    for section in &article.sections {
        xml.push_str("  <section>\n");
        if !section.title.is_empty() {
            xml.push_str("    <title>");
            xml.push_str(&escape_text(&section.title));
            xml.push_str("</title>\n");
        }
        for paragraph in &section.paragraphs {
            xml.push_str("    <para>");
            xml.push_str(&escape_text(paragraph));
            xml.push_str("</para>\n");
        }
        xml.push_str("  </section>\n");
    }
    xml.push_str("</article>\n");
    xml
}

fn parse_section(section: roxmltree::Node<'_, '_>) -> Result<Section, String> {
    let mut title = None;
    let mut paragraphs = Vec::new();
    for child in section.children() {
        if child.is_text() {
            if child
                .text()
                .is_some_and(|text| text.chars().any(|character| !character.is_whitespace()))
            {
                return Err("section contains text outside title and para".to_string());
            }
            continue;
        }
        if !child.is_element() {
            continue;
        }
        if child.tag_name().namespace() != Some(DOCBOOK) {
            return Err(format!("section contains {}", child.tag_name().name()));
        }
        match child.tag_name().name() {
            "title" if title.is_none() && paragraphs.is_empty() => {
                require_plain(child)?;
                title = Some(direct_text(child)?);
            }
            "para" => {
                require_plain(child)?;
                paragraphs.push(direct_text(child)?);
            }
            name => return Err(format!("section contains {name}")),
        }
    }
    Ok(Section {
        title: title.unwrap_or_default(),
        paragraphs,
    })
}

fn require_plain(element: roxmltree::Node<'_, '_>) -> Result<(), String> {
    if element.attributes().next().is_some() {
        return Err(format!("{} has an attribute", element.tag_name().name()));
    }
    Ok(())
}

fn direct_text(element: roxmltree::Node<'_, '_>) -> Result<String, String> {
    let mut text = String::new();
    for child in element.children() {
        if child.is_element() {
            return Err(format!(
                "{} contains {}",
                element.tag_name().name(),
                child.tag_name().name()
            ));
        }
        if let Some(value) = child.text() {
            text.push_str(value);
        }
    }
    Ok(text)
}

fn escape_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_is_a_document_title_and_one_untitled_section() {
        let xml = include_str!("../../../fixtures/hello.xml");
        let article = parse_article(xml).unwrap();
        assert_eq!(article.title, "Hello");
        assert_eq!(
            article.sections,
            vec![Section {
                title: String::new(),
                paragraphs: vec!["Hello, world.".to_string()],
            }]
        );
        assert_eq!(write_article(&article), xml);
    }

    #[test]
    fn round_trip_keeps_section_titles_and_escapes_text() {
        let article = Article {
            title: "A & B".to_string(),
            sections: vec![
                Section {
                    title: "One <two>".to_string(),
                    paragraphs: vec!["first".to_string()],
                },
                Section {
                    title: "Next".to_string(),
                    paragraphs: vec!["second".to_string(), "third".to_string()],
                },
            ],
        };
        assert_eq!(parse_article(&write_article(&article)).unwrap(), article);
    }

    #[test]
    fn rejects_a_paragraph_that_contains_an_element() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>Hello</title>
  <section>
    <para>Hello <emphasis>world</emphasis>.</para>
  </section>
</article>
"#;
        let error = parse_article(xml).unwrap_err();
        assert!(error.contains("para contains emphasis"), "{error}");
    }

    #[test]
    fn rejects_a_section_title_that_follows_a_paragraph() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>Hello</title>
  <section>
    <para>Hello, world.</para>
    <title>Too late</title>
  </section>
</article>
"#;
        let error = parse_article(xml).unwrap_err();
        assert!(error.contains("section contains title"), "{error}");
    }
}
