use api::{router, Config};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn live_router() -> axum::Router {
    let password = std::env::var("BASEX_ADMIN_PASSWORD")
        .expect("BASEX_ADMIN_PASSWORD is required for hello article tests");
    router(Config {
        basex_url: std::env::var("BASEX_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string()),
        basex_user: std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string()),
        basex_password: password,
        preferred_username: "reader".to_string(),
        base_url: "http://fedblog.test".to_string(),
        application_private_key_pem: None,
    })
}

#[tokio::test]
async fn hello_article_load_and_save_still_work() {
    let fixture = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/hello.xml"),
    )
    .expect("hello fixture");

    let save = live_router()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/pages/hello")
                .header("content-type", "application/xml")
                .body(Body::from(fixture.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        save.status().is_success(),
        "hello save still works, got {}",
        save.status()
    );

    let load = live_router()
        .oneshot(
            Request::builder()
                .uri("/api/pages/hello")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(load.status(), StatusCode::OK);
    let content_type = load
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.contains("application/xml"),
        "hello load returns XML, got {content_type}"
    );
    let bytes = load.into_body().collect().await.unwrap().to_bytes();
    let xml = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(xml.contains("<title>Hello</title>"), "hello article title");
    assert!(
        xml.contains("Hello, world."),
        "hello article body from the saved fixture"
    );
}
