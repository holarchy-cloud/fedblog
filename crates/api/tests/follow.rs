use api::{router, Config};
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tower::ServiceExt;

fn test_config() -> Config {
    Config {
        basex_url: "http://127.0.0.1:8080".to_string(),
        basex_user: "admin".to_string(),
        basex_password: "unused".to_string(),
        preferred_username: "reader".to_string(),
        base_url: "http://fedblog.test".to_string(),
        application_private_key_pem: None,
    }
}

#[derive(Clone)]
struct RemoteApplication {
    actor_id: String,
    inbox_url: String,
    received: Arc<Mutex<Vec<Value>>>,
}

impl RemoteApplication {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("remote Application bind");
        let addr = listener.local_addr().expect("remote Application addr");
        let actor_id = format!("http://{addr}/a/source/");
        let inbox_url = format!("http://{addr}/a/source/inbox");
        let received = Arc::new(Mutex::new(Vec::new()));
        let remote = Self {
            actor_id: actor_id.clone(),
            inbox_url: inbox_url.clone(),
            received: received.clone(),
        };
        let app = Router::new()
            .route("/a/source", get(remote_actor))
            .route("/a/source/", get(remote_actor))
            .route("/a/source/inbox", post(remote_inbox))
            .with_state(remote.clone());
        tokio::spawn(async move {
            axum::serve(listener, app)
                .await
                .expect("remote Application serve");
        });
        remote
    }

    fn received_follow(&self) -> bool {
        self.received.lock().unwrap().iter().any(|activity| {
            activity["type"] == "Follow"
                && activity["actor"] == "http://fedblog.test/a/reader/"
                && activity["object"].as_str().is_some_and(|object| {
                    object.trim_end_matches('/') == self.actor_id.trim_end_matches('/')
                })
        })
    }

    fn received_signed_follow(&self) -> bool {
        self.received.lock().unwrap().iter().any(|activity| {
            activity["type"] == "Follow"
                && activity["signatureHeader"]
                    .as_str()
                    .is_some_and(|signature| {
                        signature.contains("keyId=\"http://fedblog.test/a/reader/#main-key\"")
                    })
        })
    }
}

async fn remote_actor(State(remote): State<RemoteApplication>) -> axum::Json<Value> {
    axum::Json(json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": remote.actor_id,
        "type": "Application",
        "preferredUsername": "source",
        "inbox": remote.inbox_url,
        "outbox": remote.actor_id.clone() + "outbox",
    }))
}

async fn remote_inbox(
    State(remote): State<RemoteApplication>,
    headers: axum::http::HeaderMap,
    body: String,
) -> StatusCode {
    if let Ok(mut activity) = serde_json::from_str::<Value>(&body) {
        if let Some(signature) = headers
            .get("signature")
            .and_then(|value| value.to_str().ok())
        {
            activity["signatureHeader"] = json!(signature);
        }
        remote.received.lock().unwrap().push(activity);
    }
    StatusCode::ACCEPTED
}

#[tokio::test]
async fn application_sends_follow_to_remote_application() {
    let remote = RemoteApplication::start().await;
    let follow = json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "type": "Follow",
        "object": remote.actor_id,
    })
    .to_string();

    let response = router(test_config())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/outbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(follow))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(
        response.status(),
        StatusCode::ACCEPTED,
        "outbox POST of Follow is accepted"
    );
    assert!(
        remote.received_follow(),
        "fedblog Application POSTs Follow to the remote Application inbox: {:?}",
        remote.received.lock().unwrap()
    );
    assert!(
        remote.received_signed_follow(),
        "Follow delivery is signed with the Application key: {:?}",
        remote.received.lock().unwrap()
    );
}

#[tokio::test]
async fn follow_tracks_the_remote_instance() {
    let password = std::env::var("BASEX_ADMIN_PASSWORD")
        .expect("BASEX_ADMIN_PASSWORD is required for remote-instance tracking");
    let remote = RemoteApplication::start().await;
    let follow = json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "type": "Follow",
        "object": remote.actor_id,
    })
    .to_string();

    let response = router(Config {
        basex_url: std::env::var("BASEX_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string()),
        basex_user: std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string()),
        basex_password: password.clone(),
        preferred_username: "reader".to_string(),
        base_url: "http://fedblog.test".to_string(),
        application_private_key_pem: None,
    })
    .oneshot(
        Request::builder()
            .method("POST")
            .uri("/a/reader/outbox")
            .header("content-type", "application/activity+json")
            .body(Body::from(follow))
            .unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(response.status(), StatusCode::ACCEPTED);

    let authority = remote
        .actor_id
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap();
    let resource = authority.replace(':', "_");
    let stored = reqwest::Client::new()
        .get(format!(
            "http://127.0.0.1:8080/rest/federation/instances/{resource}.xml"
        ))
        .basic_auth("admin", Some(&password))
        .send()
        .await
        .expect("BaseX instance read");
    let stored_status = stored.status();
    let stored_body = stored.text().await.unwrap_or_default();
    assert_eq!(
        stored_status,
        reqwest::StatusCode::OK,
        "fedblog tracks the remote instance of the followed Application"
    );
    let xml = stored_body;
    assert!(
        xml.contains(authority),
        "stored instance names the remote authority: {xml}"
    );
    assert!(
        xml.contains(&remote.actor_id),
        "stored instance names the followed Application: {xml}"
    );
}
