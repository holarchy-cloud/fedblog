use api::{router, Config};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

fn unique_object_id(path: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    format!("http://remote.test/a/source/{path}-{nanos}/")
}

fn live_config() -> Config {
    let password = std::env::var("BASEX_ADMIN_PASSWORD")
        .expect("BASEX_ADMIN_PASSWORD is required for ingest tests");
    Config {
        basex_url: std::env::var("BASEX_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string()),
        basex_user: std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string()),
        basex_password: password,
        preferred_username: "reader".to_string(),
        base_url: "http://fedblog.test".to_string(),
        application_private_key_pem: None,
    }
}

fn object_resource(object_id: &str) -> String {
    object_id
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        + ".xml"
}

async fn ingested_resource_count(object_id: &str) -> usize {
    let password = std::env::var("BASEX_ADMIN_PASSWORD")
        .expect("BASEX_ADMIN_PASSWORD is required for ingest tests");
    let basex_url =
        std::env::var("BASEX_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let listing = reqwest::Client::new()
        .get(format!("{}/rest/objects", basex_url.trim_end_matches('/')))
        .basic_auth(
            std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string()),
            Some(&password),
        )
        .send()
        .await
        .expect("BaseX objects listing")
        .text()
        .await
        .unwrap_or_default();
    listing.matches(&object_resource(object_id)).count()
}

async fn read_ingested(object_id: &str) -> (reqwest::StatusCode, String) {
    let password = std::env::var("BASEX_ADMIN_PASSWORD")
        .expect("BASEX_ADMIN_PASSWORD is required for ingest tests");
    let basex_url =
        std::env::var("BASEX_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let response = reqwest::Client::new()
        .get(format!(
            "{}/rest/objects/{}",
            basex_url.trim_end_matches('/'),
            object_resource(object_id)
        ))
        .basic_auth(
            std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string()),
            Some(&password),
        )
        .send()
        .await
        .expect("BaseX ingested document read");
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    (status, body)
}

fn create_of_note(object_id: &str, content: &str) -> String {
    json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{object_id}activity"),
        "type": "Create",
        "actor": "http://remote.test/a/source/",
        "object": {
            "id": object_id,
            "type": "Note",
            "content": content,
            "attributedTo": "http://remote.test/a/source/"
        }
    })
    .to_string()
}

fn create_of_article(object_id: &str, name: &str, content: &str) -> String {
    json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{object_id}activity"),
        "type": "Create",
        "actor": "http://remote.test/a/source/",
        "object": {
            "id": object_id,
            "type": "Article",
            "name": name,
            "content": content,
            "attributedTo": "http://remote.test/a/source/"
        }
    })
    .to_string()
}

fn update_of_article(object_id: &str, name: &str, content: &str) -> String {
    json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{object_id}update-1"),
        "type": "Update",
        "actor": "http://remote.test/a/source/",
        "object": {
            "id": object_id,
            "type": "Article",
            "name": name,
            "content": content,
            "attributedTo": "http://remote.test/a/source/"
        }
    })
    .to_string()
}

fn update_of_note(object_id: &str, content: &str) -> String {
    json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{object_id}update-1"),
        "type": "Update",
        "actor": "http://remote.test/a/source/",
        "object": {
            "id": object_id,
            "type": "Note",
            "content": content,
            "attributedTo": "http://remote.test/a/source/"
        }
    })
    .to_string()
}

fn delete_of_object(object_id: &str) -> String {
    json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{object_id}#delete"),
        "type": "Delete",
        "actor": "http://remote.test/a/source/",
        "object": {
            "id": object_id,
            "type": "Tombstone"
        }
    })
    .to_string()
}

async fn post_inbox(body: String) -> StatusCode {
    let response = router(live_config())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/inbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    response.status()
}

#[tokio::test]
async fn inbox_create_of_article_stores_docbook_article_keyed_by_object_id() {
    let object_id = unique_object_id("delivered-article");
    let response = router(live_config())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/inbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(create_of_article(
                    &object_id,
                    "Delivered Article",
                    "<p dir=\"auto\">Article delivered to the follower</p>",
                )))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(
        response.status(),
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );

    let (status, xml) = read_ingested(&object_id).await;
    assert_eq!(
        status,
        reqwest::StatusCode::OK,
        "ingested Article is stored in BaseX keyed by the ActivityPub object id"
    );
    assert!(
        !xml.contains("<database"),
        "BaseX returned a stored Article document, not a database listing: {xml}"
    );
    assert!(
        xml.contains("http://docbook.org/ns/docbook"),
        "ingested Article is a DocBook document: {xml}"
    );
    assert!(
        xml.contains("<article"),
        "ingested Article is stored as a DocBook article: {xml}"
    );
    assert!(
        xml.contains("<title>Delivered Article</title>"),
        "DocBook article title comes from the Article name: {xml}"
    );
    assert!(
        xml.contains("<section>"),
        "ingested Article uses the DocBook section shape fedblog already edits: {xml}"
    );
    assert!(
        xml.contains("<para>Article delivered to the follower</para>"),
        "DocBook article body comes from the Article HTML content: {xml}"
    );
}

#[tokio::test]
async fn inbox_create_of_note_stores_xml_note_keyed_by_object_id() {
    let object_id = unique_object_id("log/1");
    let response = router(live_config())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/inbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(create_of_note(
                    &object_id,
                    "<p dir=\"auto\">Note delivered to the follower</p>",
                )))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(
        response.status(),
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );

    let (status, xml) = read_ingested(&object_id).await;
    assert_eq!(
        status,
        reqwest::StatusCode::OK,
        "ingested Note is stored in BaseX keyed by the ActivityPub object id"
    );
    assert!(
        !xml.contains("<database"),
        "BaseX returned a stored Note document, not a database listing: {xml}"
    );
    assert!(
        xml.contains("<note"),
        "ingested Note is stored as a small XML note document: {xml}"
    );
    assert!(
        !xml.contains("<article"),
        "ingested Note is not stored as a DocBook article: {xml}"
    );
    assert!(
        xml.contains("Note delivered to the follower"),
        "XML note document carries the Note content: {xml}"
    );
}

#[tokio::test]
async fn second_create_with_the_same_object_id_does_not_create_a_second_document() {
    let object_id = unique_object_id("repeated-article");
    let create = create_of_article(
        &object_id,
        "Repeated Article",
        "<p>First delivery of the article</p>",
    );

    for _ in 0..2 {
        let response = router(live_config())
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/a/reader/inbox")
                    .header("content-type", "application/activity+json")
                    .body(Body::from(create.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::ACCEPTED,
            "inbox POST of Create is accepted as ActivityPub delivery"
        );
    }

    assert_eq!(
        ingested_resource_count(&object_id).await,
        1,
        "a second Create with the same object id does not create a second document"
    );
    let (status, xml) = read_ingested(&object_id).await;
    assert_eq!(status, reqwest::StatusCode::OK);
    assert!(
        xml.contains("<article"),
        "the stored document remains the ingested Article: {xml}"
    );
}

#[tokio::test]
async fn create_of_a_note_does_not_remove_a_previously_ingested_article() {
    let article_id = unique_object_id("kept-article");
    let note_id = unique_object_id("log/kept-note");

    let article = router(live_config())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/inbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(create_of_article(
                    &article_id,
                    "Kept Article",
                    "<p dir=\"auto\">Article that must remain stored</p>",
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(article.status(), StatusCode::ACCEPTED);

    let note = router(live_config())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/inbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(create_of_note(
                    &note_id,
                    "<p dir=\"auto\">Later note</p>",
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(note.status(), StatusCode::ACCEPTED);

    let (article_status, article_xml) = read_ingested(&article_id).await;
    assert_eq!(article_status, reqwest::StatusCode::OK);
    assert!(
        article_xml.contains("<title>Kept Article</title>"),
        "a later Create does not remove a previously ingested Article: {article_xml}"
    );
    let (note_status, note_xml) = read_ingested(&note_id).await;
    assert_eq!(note_status, reqwest::StatusCode::OK);
    assert!(
        note_xml.contains("Later note"),
        "the later Note is stored beside the Article: {note_xml}"
    );
}

#[tokio::test]
async fn inbox_update_of_article_replaces_the_stored_docbook_article() {
    let object_id = unique_object_id("updated-article");
    assert_eq!(
        post_inbox(create_of_article(
            &object_id,
            "Original Article",
            "<p dir=\"auto\">Original article body</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );

    assert_eq!(
        post_inbox(update_of_article(
            &object_id,
            "Updated Article",
            "<p dir=\"auto\">Updated article body</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Update is accepted as ActivityPub delivery"
    );

    let (status, xml) = read_ingested(&object_id).await;
    assert_eq!(
        status,
        reqwest::StatusCode::OK,
        "updated Article remains stored in BaseX keyed by the ActivityPub object id"
    );
    assert!(
        !xml.contains("<database"),
        "BaseX returned a stored Article document, not a database listing: {xml}"
    );
    assert!(
        xml.contains("<title>Updated Article</title>"),
        "Update replaces the DocBook article title: {xml}"
    );
    assert!(
        xml.contains("<para>Updated article body</para>"),
        "Update replaces the DocBook article body: {xml}"
    );
    assert!(
        !xml.contains("Original Article"),
        "Update does not leave the previous Article title in the stored document: {xml}"
    );
    assert!(
        !xml.contains("Original article body"),
        "Update does not leave the previous Article body in the stored document: {xml}"
    );
    assert_eq!(
        ingested_resource_count(&object_id).await,
        1,
        "Update of an Article does not create a second document"
    );
}

#[tokio::test]
async fn inbox_update_of_note_replaces_the_stored_xml_note() {
    let object_id = unique_object_id("log/updated-note");
    assert_eq!(
        post_inbox(create_of_note(
            &object_id,
            "<p dir=\"auto\">Original note body</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );

    assert_eq!(
        post_inbox(update_of_note(
            &object_id,
            "<p dir=\"auto\">Updated note body</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Update is accepted as ActivityPub delivery"
    );

    let (status, xml) = read_ingested(&object_id).await;
    assert_eq!(
        status,
        reqwest::StatusCode::OK,
        "updated Note remains stored in BaseX keyed by the ActivityPub object id"
    );
    assert!(
        !xml.contains("<database"),
        "BaseX returned a stored Note document, not a database listing: {xml}"
    );
    assert!(
        xml.contains("<note"),
        "updated Note remains a small XML note document: {xml}"
    );
    assert!(
        xml.contains("Updated note body"),
        "Update replaces the Note content: {xml}"
    );
    assert!(
        !xml.contains("Original note body"),
        "Update does not leave the previous Note content in the stored document: {xml}"
    );
    assert_eq!(
        ingested_resource_count(&object_id).await,
        1,
        "Update of a Note does not create a second document"
    );
}

#[tokio::test]
async fn inbox_delete_of_article_withdraws_the_stored_document() {
    let object_id = unique_object_id("deleted-article");
    assert_eq!(
        post_inbox(create_of_article(
            &object_id,
            "Doomed Article",
            "<p dir=\"auto\">This article will be deleted</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );

    let (_, stored) = read_ingested(&object_id).await;
    assert!(
        stored.contains("<title>Doomed Article</title>"),
        "Article is stored before Delete: {stored}"
    );

    assert_eq!(
        post_inbox(delete_of_object(&object_id)).await,
        StatusCode::ACCEPTED,
        "inbox POST of Delete is accepted as ActivityPub delivery"
    );

    assert_eq!(
        ingested_resource_count(&object_id).await,
        0,
        "Delete of an Article withdraws the BaseX document keyed by the ActivityPub object id"
    );
    let (_, xml) = read_ingested(&object_id).await;
    assert!(
        xml.contains("<database") || !xml.contains("<article"),
        "BaseX no longer holds the ingested Article after Delete: {xml}"
    );
    assert!(
        !xml.contains("Doomed Article"),
        "Delete removes the Article title from BaseX: {xml}"
    );
}

#[tokio::test]
async fn inbox_delete_of_note_withdraws_the_stored_document() {
    let object_id = unique_object_id("log/deleted-note");
    assert_eq!(
        post_inbox(create_of_note(
            &object_id,
            "<p dir=\"auto\">This note will be deleted</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );

    let (_, stored) = read_ingested(&object_id).await;
    assert!(
        stored.contains("This note will be deleted"),
        "Note is stored before Delete: {stored}"
    );

    assert_eq!(
        post_inbox(delete_of_object(&object_id)).await,
        StatusCode::ACCEPTED,
        "inbox POST of Delete is accepted as ActivityPub delivery"
    );

    assert_eq!(
        ingested_resource_count(&object_id).await,
        0,
        "Delete of a Note withdraws the BaseX document keyed by the ActivityPub object id"
    );
    let (_, xml) = read_ingested(&object_id).await;
    assert!(
        xml.contains("<database") || !xml.contains("<note"),
        "BaseX no longer holds the ingested Note after Delete: {xml}"
    );
    assert!(
        !xml.contains("This note will be deleted"),
        "Delete removes the Note content from BaseX: {xml}"
    );
}

#[tokio::test]
async fn repeated_activity_id_does_not_undo_a_later_update() {
    let object_id = unique_object_id("duplicate-activity-article");
    let create = create_of_article(
        &object_id,
        "Original Duplicate Article",
        "<p dir=\"auto\">Original duplicate article body</p>",
    );
    assert_eq!(
        post_inbox(create.clone()).await,
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );
    assert_eq!(
        post_inbox(update_of_article(
            &object_id,
            "Updated Duplicate Article",
            "<p dir=\"auto\">Updated duplicate article body</p>",
        ))
        .await,
        StatusCode::ACCEPTED,
        "inbox POST of Update is accepted as ActivityPub delivery"
    );

    assert_eq!(
        post_inbox(create).await,
        StatusCode::ACCEPTED,
        "inbox POST of a repeated activity id is accepted as ActivityPub delivery"
    );

    let (status, xml) = read_ingested(&object_id).await;
    assert_eq!(status, reqwest::StatusCode::OK);
    assert!(
        !xml.contains("<database"),
        "BaseX returned a stored Article document, not a database listing: {xml}"
    );
    assert!(
        xml.contains("<title>Updated Duplicate Article</title>"),
        "a repeated Create activity id does not replace the later Update: {xml}"
    );
    assert!(
        xml.contains("<para>Updated duplicate article body</para>"),
        "a repeated Create activity id leaves the updated Article body: {xml}"
    );
    assert!(
        !xml.contains("Original Duplicate Article"),
        "a repeated Create activity id does not restore the original Article title: {xml}"
    );
}

#[tokio::test]
async fn repeated_create_activity_id_does_not_restore_a_deleted_document() {
    let object_id = unique_object_id("duplicate-after-delete");
    let create = create_of_article(
        &object_id,
        "Deleted Then Repeated",
        "<p dir=\"auto\">This article is deleted before the Create is repeated</p>",
    );
    assert_eq!(
        post_inbox(create.clone()).await,
        StatusCode::ACCEPTED,
        "inbox POST of Create is accepted as ActivityPub delivery"
    );
    assert_eq!(
        post_inbox(delete_of_object(&object_id)).await,
        StatusCode::ACCEPTED,
        "inbox POST of Delete is accepted as ActivityPub delivery"
    );
    assert_eq!(
        ingested_resource_count(&object_id).await,
        0,
        "Delete withdraws the stored Article before the repeated Create"
    );

    assert_eq!(
        post_inbox(create).await,
        StatusCode::ACCEPTED,
        "inbox POST of a repeated activity id is accepted as ActivityPub delivery"
    );

    assert_eq!(
        ingested_resource_count(&object_id).await,
        0,
        "a repeated Create activity id does not restore a deleted document"
    );
}
