use axum::extract::State;
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use tower_http::cors::CorsLayer;

const DOCUMENT_PATH: &str = "/rest/pages/hello.xml";

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    document_url: String,
    user: String,
    password: String,
}

#[tokio::main]
async fn main() {
    let basex_url =
        std::env::var("BASEX_URL").unwrap_or_else(|_| "http://host.docker.internal:8080".to_string());
    let user = std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("BASEX_ADMIN_PASSWORD").unwrap_or_else(|_| {
        eprintln!("BASEX_ADMIN_PASSWORD is not set");
        std::process::exit(1);
    });
    let document_url = format!("{}{DOCUMENT_PATH}", basex_url.trim_end_matches('/'));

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
        user,
        password,
    };
    let app = Router::new()
        .route("/api/pages/hello", get(load_hello).put(save_hello))
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("bind 0.0.0.0:3000");
    axum::serve(listener, app).await.expect("serve");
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
