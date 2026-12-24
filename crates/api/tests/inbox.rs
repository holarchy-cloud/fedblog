use api::{router, Config};
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use base64::Engine;
use rand::rngs::OsRng;
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::EncodePublicKey;
use rsa::signature::{SignatureEncoding, Signer};
use rsa::RsaPrivateKey;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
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

fn accept_of_follow(actor_id: &str) -> String {
    json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{actor_id}application-follows/1/accept"),
        "type": "Accept",
        "actor": actor_id,
        "object": {
            "id": "http://fedblog.test/a/reader/#follow/1",
            "type": "Follow",
            "actor": "http://fedblog.test/a/reader/",
            "object": actor_id
        }
    })
    .to_string()
}

#[derive(Clone)]
struct RemoteActor {
    actor_id: String,
    public_key_pem: String,
}

impl RemoteActor {
    async fn start() -> (Self, RsaPrivateKey) {
        let private_key = RsaPrivateKey::new(&mut OsRng, 2048).expect("remote key");
        let public_key_pem = private_key
            .to_public_key()
            .to_public_key_pem(rsa::pkcs8::LineEnding::LF)
            .expect("public key pem");
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("remote actor bind");
        let addr = listener.local_addr().expect("remote actor addr");
        let actor_id = format!("http://{addr}/a/source/");
        let remote = Self {
            actor_id: actor_id.clone(),
            public_key_pem,
        };
        let app = Router::new()
            .route("/a/source", get(remote_actor))
            .route("/a/source/", get(remote_actor))
            .with_state(remote.clone());
        tokio::spawn(async move {
            axum::serve(listener, app)
                .await
                .expect("remote actor serve");
        });
        (remote, private_key)
    }
}

async fn remote_actor(State(remote): State<RemoteActor>) -> axum::Json<Value> {
    axum::Json(json!({
        "@context": [
            "https://www.w3.org/ns/activitystreams",
            "https://w3id.org/security/v1"
        ],
        "id": remote.actor_id,
        "type": "Application",
        "preferredUsername": "source",
        "inbox": format!("{}inbox", remote.actor_id),
        "outbox": format!("{}outbox", remote.actor_id),
        "publicKey": {
            "id": format!("{}#main-key", remote.actor_id),
            "owner": remote.actor_id,
            "publicKeyPem": remote.public_key_pem,
        }
    }))
}

fn signed_headers(
    private_key: &RsaPrivateKey,
    actor_id: &str,
    body: &str,
) -> Vec<(String, String)> {
    let date = "Thu, 24 Dec 2026 18:00:00 GMT";
    let digest = format!(
        "SHA-256={}",
        base64::engine::general_purpose::STANDARD.encode(Sha256::digest(body.as_bytes()))
    );
    let signing_string = format!(
        "(request-target): post /a/reader/inbox\nhost: fedblog.test\ndate: {date}\ndigest: {digest}"
    );
    let signing_key = SigningKey::<Sha256>::new(private_key.clone());
    let signature = signing_key.sign(signing_string.as_bytes());
    let signature_b64 = base64::engine::general_purpose::STANDARD.encode(signature.to_bytes());
    vec![
        ("Host".into(), "fedblog.test".into()),
        ("Date".into(), date.into()),
        ("Digest".into(), digest),
        (
            "Signature".into(),
            format!(
                "keyId=\"{actor_id}#main-key\",algorithm=\"rsa-sha256\",headers=\"(request-target) host date digest\",signature=\"{signature_b64}\""
            ),
        ),
    ]
}

#[tokio::test]
async fn inbox_accepts_unsigned_accept_of_follow() {
    let response = test_router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/a/reader/inbox")
                .header("content-type", "application/activity+json")
                .body(Body::from(accept_of_follow(
                    "http://remote.test/a/source/",
                )))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(
        response.status(),
        StatusCode::ACCEPTED,
        "inbox POST of Follow-related Accept is accepted as ActivityPub delivery"
    );
}

#[tokio::test]
async fn inbox_verifies_present_signature() {
    let (remote, private_key) = RemoteActor::start().await;
    let body = accept_of_follow(&remote.actor_id);
    let mut request = Request::builder()
        .method("POST")
        .uri("/a/reader/inbox")
        .header("content-type", "application/activity+json");
    for (name, value) in signed_headers(&private_key, &remote.actor_id, &body) {
        request = request.header(name, value);
    }
    let response = test_router()
        .oneshot(request.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    assert_eq!(
        response.status(),
        StatusCode::ACCEPTED,
        "inbox verifies a present HTTP signature"
    );
}

#[tokio::test]
async fn inbox_rejects_invalid_signature() {
    let (remote, private_key) = RemoteActor::start().await;
    let body = accept_of_follow(&remote.actor_id);
    let mut headers = signed_headers(&private_key, &remote.actor_id, &body);
    if let Some((_, signature)) = headers.iter_mut().find(|(name, _)| name == "Signature") {
        signature.push_str("tampered");
    }
    let mut request = Request::builder()
        .method("POST")
        .uri("/a/reader/inbox")
        .header("content-type", "application/activity+json");
    for (name, value) in headers {
        request = request.header(name, value);
    }
    let response = test_router()
        .oneshot(request.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "inbox rejects an invalid HTTP signature"
    );
}
