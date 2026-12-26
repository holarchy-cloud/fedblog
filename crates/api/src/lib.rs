use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Json;
use axum::Router;
use base64::Engine;
use rand::rngs::OsRng;
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::pkcs1v15::{Signature, SigningKey, VerifyingKey};
use rsa::pkcs8::{
    DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding,
};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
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
    pub application_private_key_pem: Option<String>,
}

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    document_url: String,
    basex_url: String,
    user: String,
    password: String,
    preferred_username: String,
    base_url: String,
    public_key_pem: String,
    private_key: RsaPrivateKey,
}

pub fn router(config: Config) -> Router {
    let document_url = format!("{}{DOCUMENT_PATH}", config.basex_url.trim_end_matches('/'));
    let base_url = config.base_url.trim_end_matches('/').to_string();

    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://127.0.0.1:8081"),
            HeaderValue::from_static("http://localhost:8081"),
        ])
        .allow_methods([Method::GET, Method::PUT, Method::POST])
        .allow_headers([header::CONTENT_TYPE]);

    let private_key = config
        .application_private_key_pem
        .as_deref()
        .and_then(|pem| RsaPrivateKey::from_pkcs8_pem(pem).ok())
        .unwrap_or_else(|| RsaPrivateKey::new(&mut OsRng, 2048).expect("Application key"));
    let public_key_pem = private_key
        .to_public_key()
        .to_public_key_pem(LineEnding::LF)
        .expect("Application public key");

    let state = AppState {
        client: reqwest::Client::new(),
        document_url,
        basex_url: config.basex_url.trim_end_matches('/').to_string(),
        user: config.basex_user,
        password: config.basex_password,
        preferred_username: config.preferred_username,
        base_url,
        public_key_pem,
        private_key,
    };

    Router::new()
        .route("/api/pages/hello", get(load_hello).put(save_hello))
        .route("/a/{name}", get(application_actor))
        .route("/a/{name}/", get(application_actor))
        .route("/a/{name}/inbox", post(application_inbox))
        .route("/a/{name}/inbox/", post(application_inbox))
        .route("/a/{name}/outbox", post(application_outbox))
        .route("/a/{name}/outbox/", post(application_outbox))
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

    let actor_id = local_application_id(&state);
    let document = json!({
        "@context": [
            "https://www.w3.org/ns/activitystreams",
            "https://w3id.org/security/v1"
        ],
        "id": actor_id,
        "type": "Application",
        "preferredUsername": state.preferred_username,
        "inbox": format!("{actor_id}inbox"),
        "outbox": format!("{actor_id}outbox"),
        "publicKey": {
            "id": format!("{actor_id}#main-key"),
            "owner": actor_id,
            "publicKeyPem": state.public_key_pem,
        },
    });

    (
        [(header::CONTENT_TYPE, ACTIVITY_JSON)],
        Json::<Value>(document),
    )
        .into_response()
}

async fn application_inbox(
    Path(name): Path<String>,
    State(state): State<AppState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if name != state.preferred_username {
        return StatusCode::NOT_FOUND.into_response();
    }

    let activity: Value = match serde_json::from_str(&body) {
        Ok(activity) => activity,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    let Some(actor_id) = activity_actor_id(&activity).map(str::to_string) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    if headers.contains_key("signature")
        && !verify_inbox_signature(&state, &method, &uri, &headers, &body, &actor_id).await
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    // A remote Application may reuse one Accept id for every Accept of a Follow.
    // Recording an accepted Follow is idempotent, so a repeat is processed again.
    let is_accept = activity["type"].as_str() == Some("Accept");
    if let Some(activity_id) = activity["id"].as_str() {
        if !is_accept && activity_already_seen(&state, activity_id).await {
            return StatusCode::ACCEPTED.into_response();
        }
    }

    track_remote_instance(&state, &actor_id).await;
    let processed = ingest_activity(&state, &activity).await;
    if processed {
        if let Some(activity_id) = activity["id"].as_str() {
            record_activity(&state, activity_id).await;
        }
    }
    StatusCode::ACCEPTED.into_response()
}

fn activity_resource(activity_id: &str) -> String {
    format!("activities/{}", object_resource(activity_id))
}

async fn activity_already_seen(state: &AppState, activity_id: &str) -> bool {
    let Ok(response) = state
        .client
        .get(format!(
            "{}/rest/federation/{}",
            state.basex_url,
            activity_resource(activity_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .send()
        .await
    else {
        return false;
    };
    let Ok(xml) = response.text().await else {
        return false;
    };
    xml.contains("<activity") && !xml.contains("<database")
}

async fn record_activity(state: &AppState, activity_id: &str) {
    ensure_basex_database(state, "federation").await;
    let xml = format!("<activity><id>{}</id></activity>", xml_escape(activity_id));
    let _ = state
        .client
        .put(format!(
            "{}/rest/federation/{}",
            state.basex_url,
            activity_resource(activity_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(xml)
        .send()
        .await;
}

async fn ingest_activity(state: &AppState, activity: &Value) -> bool {
    match activity["type"].as_str() {
        Some("Create") | Some("Update") => ingest_object(state, activity).await,
        Some("Delete") => withdraw_object(state, activity).await,
        Some("Accept") => record_accepted_follow(state, activity).await,
        _ => true,
    }
}

fn local_application_id(state: &AppState) -> String {
    format!("{}/a/{}/", state.base_url, state.preferred_username)
}

fn accepted_follow(state: &AppState, activity: &Value) -> Option<(Option<String>, String)> {
    let object = &activity["object"];
    if object["type"].as_str() != Some("Follow") {
        return None;
    }
    let follow_actor = object["actor"]
        .as_str()
        .or_else(|| object["actor"]["id"].as_str())?;
    if follow_actor.trim_end_matches('/') != local_application_id(state).trim_end_matches('/') {
        return None;
    }
    let remote_actor_id = object["object"]
        .as_str()
        .or_else(|| object["object"]["id"].as_str())?;
    if let Some(accept_actor) = activity_actor_id(activity) {
        if accept_actor.trim_end_matches('/') != remote_actor_id.trim_end_matches('/') {
            return None;
        }
    }
    Some((
        object["id"].as_str().map(str::to_string),
        remote_actor_id.to_string(),
    ))
}

async fn outgoing_follow_was_sent(
    state: &AppState,
    follow_id: Option<&str>,
    remote_actor_id: &str,
) -> bool {
    let Ok(response) = state
        .client
        .get(format!(
            "{}/rest/federation/outgoing/{}",
            state.basex_url,
            object_resource(remote_actor_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .send()
        .await
    else {
        return false;
    };
    let Ok(xml) = response.text().await else {
        return false;
    };
    if xml_tag(&xml, "actor").as_deref() != Some(remote_actor_id) {
        return false;
    }
    match follow_id {
        Some(id) => xml_tag(&xml, "id").as_deref() == Some(id),
        None => true,
    }
}

async fn record_outgoing_follow(state: &AppState, follow_id: &str, remote_actor_id: &str) -> bool {
    let xml = format!(
        "<follow><id>{}</id><actor>{}</actor></follow>",
        xml_escape(follow_id),
        xml_escape(remote_actor_id)
    );
    ensure_basex_database(state, "federation").await;
    state
        .client
        .put(format!(
            "{}/rest/federation/outgoing/{}",
            state.basex_url,
            object_resource(remote_actor_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(xml)
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

async fn record_accepted_follow(state: &AppState, activity: &Value) -> bool {
    let Some((follow_id, remote_actor_id)) = accepted_follow(state, activity) else {
        return true;
    };
    if !outgoing_follow_was_sent(state, follow_id.as_deref(), &remote_actor_id).await {
        return true;
    }
    let xml = format!(
        "<follow><actor>{}</actor></follow>",
        xml_escape(&remote_actor_id)
    );
    ensure_basex_database(state, "federation").await;
    state
        .client
        .put(format!(
            "{}/rest/federation/follows/{}",
            state.basex_url,
            object_resource(&remote_actor_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(xml)
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

async fn ingest_object(state: &AppState, activity: &Value) -> bool {
    let object = &activity["object"];
    let Some(object_id) = object["id"].as_str() else {
        return true;
    };
    match object["type"].as_str() {
        Some("Article") => store_ingested(state, object_id, &article_to_docbook(object)).await,
        Some("Note") => store_ingested(state, object_id, &note_to_xml(object)).await,
        _ => true,
    }
}

async fn withdraw_object(state: &AppState, activity: &Value) -> bool {
    let Some(object_id) = activity_object_id(activity) else {
        return true;
    };
    state
        .client
        .delete(format!(
            "{}/rest/objects/{}",
            state.basex_url,
            object_resource(object_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

fn note_to_xml(note: &Value) -> String {
    let content = xml_escape(note["content"].as_str().unwrap_or(""));
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<note>\n  <content>{content}</content>\n</note>\n"
    )
}

fn article_to_docbook(article: &Value) -> String {
    let title = xml_escape(article["name"].as_str().unwrap_or(""));
    let body = html_to_docbook_paras(article["content"].as_str().unwrap_or(""));
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<article xmlns=\"http://docbook.org/ns/docbook\" version=\"5.2\">\n  <title>{title}</title>\n  <section>\n{body}  </section>\n</article>\n"
    )
}

fn html_to_docbook_paras(html: &str) -> String {
    let mut paragraphs = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut offset = 0;
    while let Some(relative_start) = find_paragraph_open(&lower[offset..]) {
        let start = offset + relative_start;
        let Some(open_end) = lower[start..].find('>') else {
            break;
        };
        let inner_start = start + open_end + 1;
        let Some(relative_close) = lower[inner_start..].find("</p>") else {
            break;
        };
        paragraphs.push(strip_tags(&html[inner_start..inner_start + relative_close]));
        offset = inner_start + relative_close + 4;
    }
    if paragraphs.is_empty() {
        paragraphs.push(strip_tags(html));
    }
    paragraphs
        .into_iter()
        .map(|paragraph| paragraph.trim().to_string())
        .filter(|paragraph| !paragraph.is_empty())
        .map(|paragraph| format!("    <para>{}</para>\n", xml_escape(&paragraph)))
        .collect()
}

fn find_paragraph_open(html: &str) -> Option<usize> {
    let mut search_from = 0;
    while let Some(relative) = html[search_from..].find("<p") {
        let start = search_from + relative;
        let after_name = html[start + 2..].chars().next();
        if after_name.is_some_and(|ch| ch == '>' || ch == '/' || ch.is_ascii_whitespace()) {
            return Some(start);
        }
        search_from = start + 2;
    }
    None
}

fn strip_tags(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    text
}

fn object_resource(object_id: &str) -> String {
    let mut resource = String::with_capacity(object_id.len() * 2 + 4);
    for byte in object_id.as_bytes() {
        resource.push_str(&format!("{byte:02x}"));
    }
    resource.push_str(".xml");
    resource
}

async fn store_ingested(state: &AppState, object_id: &str, xml: &str) -> bool {
    ensure_basex_database(state, "objects").await;
    state
        .client
        .put(format!(
            "{}/rest/objects/{}",
            state.basex_url,
            object_resource(object_id)
        ))
        .basic_auth(&state.user, Some(&state.password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(xml.to_string())
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

async fn ensure_basex_database(state: &AppState, name: &str) {
    let url = format!("{}/rest/{name}", state.basex_url);
    let exists = state
        .client
        .get(&url)
        .basic_auth(&state.user, Some(&state.password))
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false);
    if exists {
        return;
    }
    let _ = state
        .client
        .put(&url)
        .basic_auth(&state.user, Some(&state.password))
        .send()
        .await;
}

async fn verify_inbox_signature(
    state: &AppState,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
    body: &str,
    actor_id: &str,
) -> bool {
    let Some(signature_header) = headers
        .get("signature")
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Some(params) = parse_signature_header(signature_header) else {
        return false;
    };
    if !params
        .key_id
        .as_deref()
        .is_some_and(|key_id| key_id.starts_with(actor_id.trim_end_matches('/')))
    {
        return false;
    }
    if !params.headers.iter().any(|name| name == "(request-target)")
        || !params.headers.iter().any(|name| name == "digest")
    {
        return false;
    }
    let Some(digest_header) = headers.get("digest").and_then(|value| value.to_str().ok()) else {
        return false;
    };
    if !digest_matches(digest_header, body) {
        return false;
    }

    let Ok(actor) = fetch_actor(state, actor_id).await else {
        return false;
    };
    let Some(pem) = actor["publicKey"]["publicKeyPem"].as_str() else {
        return false;
    };
    let Ok(public_key) =
        RsaPublicKey::from_public_key_pem(pem).or_else(|_| RsaPublicKey::from_pkcs1_pem(pem))
    else {
        return false;
    };

    let signing_string = params
        .headers
        .iter()
        .map(|name| {
            if name == "(request-target)" {
                let path = uri
                    .path_and_query()
                    .map(|value| value.as_str())
                    .unwrap_or("/");
                format!(
                    "(request-target): {} {path}",
                    method.as_str().to_lowercase()
                )
            } else {
                let value = headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("");
                format!("{name}: {value}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let Ok(signature_bytes) = base64::engine::general_purpose::STANDARD.decode(params.signature)
    else {
        return false;
    };
    let Ok(signature) = Signature::try_from(signature_bytes.as_slice()) else {
        return false;
    };
    VerifyingKey::<Sha256>::new(public_key)
        .verify(signing_string.as_bytes(), &signature)
        .is_ok()
}

struct SignatureParams {
    key_id: Option<String>,
    headers: Vec<String>,
    signature: String,
}

fn parse_signature_header(header: &str) -> Option<SignatureParams> {
    let mut key_id = None;
    let mut headers = None;
    let mut signature = None;
    for part in header.split(',') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("keyId=") {
            key_id = Some(value.trim_matches('"').to_string());
        } else if let Some(value) = part.strip_prefix("headers=") {
            headers = Some(
                value
                    .trim_matches('"')
                    .split_whitespace()
                    .map(|name| name.to_ascii_lowercase())
                    .collect::<Vec<_>>(),
            );
        } else if let Some(value) = part.strip_prefix("signature=") {
            signature = Some(value.trim_matches('"').to_string());
        }
    }
    Some(SignatureParams {
        key_id,
        headers: headers?,
        signature: signature?,
    })
}

fn digest_matches(digest_header: &str, body: &str) -> bool {
    let Some(value) = digest_header.strip_prefix("SHA-256=") else {
        return false;
    };
    let expected =
        base64::engine::general_purpose::STANDARD.encode(Sha256::digest(body.as_bytes()));
    value == expected
}

async fn fetch_actor(state: &AppState, actor_id: &str) -> Result<Value, ()> {
    let actor_bytes = state
        .client
        .get(actor_id)
        .header(header::ACCEPT, ACTIVITY_JSON)
        .send()
        .await
        .map_err(|_| ())?
        .error_for_status()
        .map_err(|_| ())?
        .bytes()
        .await
        .map_err(|_| ())?;
    serde_json::from_slice(&actor_bytes).map_err(|_| ())
}

fn activity_actor_id(activity: &Value) -> Option<&str> {
    activity["actor"]
        .as_str()
        .or_else(|| activity["actor"]["id"].as_str())
}

fn activity_object_id(activity: &Value) -> Option<&str> {
    activity["object"]
        .as_str()
        .or_else(|| activity["object"]["id"].as_str())
}

async fn application_outbox(
    Path(name): Path<String>,
    State(state): State<AppState>,
    body: String,
) -> impl IntoResponse {
    if name != state.preferred_username {
        return StatusCode::NOT_FOUND.into_response();
    }

    let activity: Value = match serde_json::from_str(&body) {
        Ok(activity) => activity,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    if activity["type"].as_str() != Some("Follow") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(target_id) = activity_object_id(&activity) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    match send_follow(&state, target_id).await {
        Ok(()) => StatusCode::ACCEPTED.into_response(),
        Err(_) => StatusCode::BAD_GATEWAY.into_response(),
    }
}

async fn send_follow(state: &AppState, target_id: &str) -> Result<(), ()> {
    let actor = fetch_actor(state, target_id).await?;
    let inbox = actor["inbox"].as_str().unwrap_or(target_id);
    let actor_id = local_application_id(state);
    let follow_id = format!("{actor_id}#follow/{}", target_id.trim_end_matches('/'));
    let follow = json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": follow_id,
        "type": "Follow",
        "actor": actor_id,
        "object": target_id,
    });
    let body = follow.to_string();
    let inbox_url = reqwest::Url::parse(inbox).map_err(|_| ())?;
    let path = inbox_url.path();
    let host = inbox_url.host_str().ok_or(())?;
    let date = http_date();
    let digest = format!(
        "SHA-256={}",
        base64::engine::general_purpose::STANDARD.encode(Sha256::digest(body.as_bytes()))
    );
    let signing_string =
        format!("(request-target): post {path}\nhost: {host}\ndate: {date}\ndigest: {digest}");
    let signature =
        SigningKey::<Sha256>::new(state.private_key.clone()).sign(signing_string.as_bytes());
    let signature_b64 = base64::engine::general_purpose::STANDARD.encode(signature.to_bytes());
    let signature_header = format!(
        "keyId=\"{actor_id}#main-key\",algorithm=\"rsa-sha256\",headers=\"(request-target) host date digest\",signature=\"{signature_b64}\""
    );
    // The remote Application may deliver Accept before this POST returns, so the
    // Follow must already be stored for that Accept to match.
    if !record_outgoing_follow(state, &follow_id, target_id).await {
        return Err(());
    }
    state
        .client
        .post(inbox)
        .header(header::CONTENT_TYPE, ACTIVITY_JSON)
        .header(header::HOST, host)
        .header(header::DATE, date)
        .header("Digest", digest)
        .header("Signature", signature_header)
        .body(body)
        .send()
        .await
        .map_err(|_| ())?
        .error_for_status()
        .map_err(|_| ())?;
    track_remote_instance(state, target_id).await;
    Ok(())
}

fn http_date() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // Presence checks Date freshness; emit IMF-fixdate.
    chrono_like_imf_fixdate(now)
}

fn chrono_like_imf_fixdate(secs: u64) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let days = secs / 86400;
    let tod = secs % 86400;
    let hour = tod / 3600;
    let min = (tod % 3600) / 60;
    let sec = tod % 60;
    let weekday = DAYS[(days % 7) as usize];
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{weekday}, {day:02} {} {year} {hour:02}:{min:02}:{sec:02} GMT",
        MONTHS[(month - 1) as usize]
    )
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

fn actor_authority(actor_id: &str) -> Option<String> {
    let without_scheme = actor_id
        .strip_prefix("https://")
        .or_else(|| actor_id.strip_prefix("http://"))?;
    let authority = without_scheme.split('/').next()?.to_string();
    if authority.is_empty() {
        None
    } else {
        Some(authority)
    }
}

async fn track_remote_instance(state: &AppState, actor_id: &str) {
    let Some(authority) = actor_authority(actor_id) else {
        return;
    };
    let resource = authority.replace(':', "_");
    let xml = format!(
        "<instance><host>{}</host><actor>{}</actor></instance>",
        xml_escape(&authority),
        xml_escape(actor_id)
    );
    ensure_basex_database(state, "federation").await;
    let _ = state
        .client
        .put(format!(
            "{}/rest/federation/instances/{resource}.xml",
            state.basex_url
        ))
        .basic_auth(&state.user, Some(&state.password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(xml)
        .send()
        .await;
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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
    (status, [(header::CONTENT_TYPE, "application/xml")], bytes).into_response()
}

pub async fn load_or_create_application_key(config: &Config) -> String {
    let client = reqwest::Client::new();
    let basex_url = config.basex_url.trim_end_matches('/');
    let key_url = format!("{basex_url}/rest/federation/application.xml");
    if let Ok(response) = client
        .get(&key_url)
        .basic_auth(&config.basex_user, Some(&config.basex_password))
        .send()
        .await
    {
        if response.status().is_success() {
            if let Ok(xml) = response.text().await {
                if let Some(pem) = xml_tag(&xml, "privateKeyPem") {
                    return pem;
                }
            }
        }
    }

    let private_key = RsaPrivateKey::new(&mut OsRng, 2048).expect("Application key");
    let private_key_pem = private_key
        .to_pkcs8_pem(LineEnding::LF)
        .expect("Application private key")
        .to_string();
    let public_key_pem = private_key
        .to_public_key()
        .to_public_key_pem(LineEnding::LF)
        .expect("Application public key");
    let xml = format!(
        "<application><privateKeyPem>{}</privateKeyPem><publicKeyPem>{}</publicKeyPem></application>",
        xml_escape(&private_key_pem),
        xml_escape(&public_key_pem)
    );
    let federation_url = format!("{basex_url}/rest/federation");
    let federation_exists = client
        .get(&federation_url)
        .basic_auth(&config.basex_user, Some(&config.basex_password))
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false);
    if !federation_exists {
        let _ = client
            .put(&federation_url)
            .basic_auth(&config.basex_user, Some(&config.basex_password))
            .send()
            .await;
    }
    let _ = client
        .put(&key_url)
        .basic_auth(&config.basex_user, Some(&config.basex_password))
        .header(header::CONTENT_TYPE, "application/xml")
        .body(xml)
        .send()
        .await;
    private_key_pem
}

fn xml_tag(xml: &str, tag: &str) -> Option<String> {
    let start = format!("<{tag}>");
    let end = format!("</{tag}>");
    let from = xml.find(&start)? + start.len();
    let to = xml[from..].find(&end)? + from;
    Some(
        xml[from..to]
            .replace("&quot;", "\"")
            .replace("&gt;", ">")
            .replace("&lt;", "<")
            .replace("&amp;", "&"),
    )
}

fn gateway_error(error: reqwest::Error) -> axum::response::Response {
    (
        StatusCode::BAD_GATEWAY,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        error.to_string(),
    )
        .into_response()
}
