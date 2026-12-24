use api::{router, Config};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn test_router() -> axum::Router {
    router(Config {
        basex_url: "http://127.0.0.1:8080".to_string(),
        basex_user: "admin".to_string(),
        basex_password: "unused".to_string(),
        preferred_username: "reader".to_string(),
        base_url: "http://fedblog.test".to_string(),
        application_private_key_pem: None,
    })
}

#[tokio::test]
async fn unsigned_get_returns_application_actor_document() {
    let response = test_router()
        .oneshot(
            Request::builder()
                .uri("/a/reader/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.contains("application/activity+json"),
        "actor GET returns ActivityPub, got {content_type}"
    );

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["type"], "Application");
    assert_eq!(body["preferredUsername"], "reader");
    assert_eq!(body["id"], "http://fedblog.test/a/reader/");
    assert_eq!(body["inbox"], "http://fedblog.test/a/reader/inbox");
    assert_eq!(body["outbox"], "http://fedblog.test/a/reader/outbox");
    assert_eq!(body["publicKey"]["owner"], "http://fedblog.test/a/reader/");
    assert_eq!(
        body["publicKey"]["id"],
        "http://fedblog.test/a/reader/#main-key"
    );
    assert!(
        body["publicKey"]["publicKeyPem"]
            .as_str()
            .is_some_and(|pem| pem.contains("BEGIN PUBLIC KEY")),
        "actor document advertises the Application public key"
    );
}

#[tokio::test]
async fn actor_document_uses_configured_preferred_username() {
    let app = router(Config {
        basex_url: "http://127.0.0.1:8080".to_string(),
        basex_user: "admin".to_string(),
        basex_password: "unused".to_string(),
        preferred_username: "dispatch".to_string(),
        base_url: "http://fedblog.test".to_string(),
        application_private_key_pem: None,
    });

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/a/dispatch/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["preferredUsername"], "dispatch");
    assert_eq!(body["id"], "http://fedblog.test/a/dispatch/");
    assert_eq!(body["inbox"], "http://fedblog.test/a/dispatch/inbox");
    assert_eq!(body["outbox"], "http://fedblog.test/a/dispatch/outbox");

    let other = app
        .oneshot(
            Request::builder()
                .uri("/a/reader/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(other.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn slashless_actor_get_returns_application_document() {
    let response = test_router()
        .oneshot(
            Request::builder()
                .uri("/a/reader")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["type"], "Application");
    assert_eq!(body["id"], "http://fedblog.test/a/reader/");
}
