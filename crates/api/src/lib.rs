use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Json;
use axum::Router;
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

const DOCUMENT_PATH: &str = "/rest/pages/hello.xml";
const ACTIVITY_JSON: &str = "application/activity+json";

#[derive(Clone)]
pub struct Config {
    pub basex_url: String,
    pub basex_user: String,
    pub basex_password: String,
    pub preferred_username: String,
    pub base_url: String,
}

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    document_url: String,
    user: String,
    password: String,
    preferred_username: String,
    base_url: String,
}

pub fn router(config: Config) -> Router {
    let document_url = format!(
        "{}{DOCUMENT_PATH}",
        config.basex_url.trim_end_matches('/')
    );
    let base_url = config.base_url.trim_end_matches('/').to_string();

    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://127.0.0.1:8081"),
            HeaderValue::from_static("http://localhost:8081"),
        ])
        .allow_methods([Method::GET, Method::PUT])
        .allow_headers([header::CONTENT_TYPE]);

    let state = AppState {
        client: reqwest::Client::new(),
        document_url,
        user: config.basex_user,
        password: config.basex_password,
        preferred_username: config.preferred_username,
        base_url,
    };

    Router::new()
        .route("/api/pages/hello", get(load_hello).put(save_hello))
        .route("/a/{name}", get(application_actor))
        .route("/a/{name}/", get(application_actor))
        .layer(cors)
        .with_state(state)
}

async fn application_actor(
    Path(name): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    if name != state.preferred_username {
        return StatusCode::NOT_FOUND.into_response();
    }

    let actor_id = format!("{}/a/{}/", state.base_url, state.preferred_username);
    let document = json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": actor_id,
        "type": "Application",
        "preferredUsername": state.preferred_username,
        "inbox": format!("{actor_id}inbox"),
        "outbox": format!("{actor_id}outbox"),
    });

    (
        [(header::CONTENT_TYPE, ACTIVITY_JSON)],
        Json::<Value>(document),
    )
        .into_response()
}

async fn load_hello(State(state): State<AppState>) -> impl IntoResponse {
    match state
        .client
        .get(&state.document_url)
        .basic_auth(&state.user, Some(&state.password))
        .send()
        .await
    {
        Ok(response) => forward(response).await,
        Err(error) => gateway_error(error),
    }
}

async fn save_hello(State(state): State<AppState>, body: String) -> impl IntoResponse {
    match state
        .client
        .put(&state.document_url)
        .basic_auth(&state.user, Some(&state.password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(body)
        .send()
        .await
    {
        Ok(response) => forward(response).await,
        Err(error) => gateway_error(error),
    }
}

async fn forward(response: reqwest::Response) -> axum::response::Response {
    let status =
        StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let bytes = response.bytes().await.unwrap_or_default();
    (
        status,
        [(header::CONTENT_TYPE, "application/xml")],
        bytes,
    )
        .into_response()
}

fn gateway_error(error: reqwest::Error) -> axum::response::Response {
    (
        StatusCode::BAD_GATEWAY,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        error.to_string(),
    )
        .into_response()
}
