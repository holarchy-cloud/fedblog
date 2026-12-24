use api::{load_or_create_application_key, router, Config};

#[tokio::main]
async fn main() {
    let basex_url =
        std::env::var("BASEX_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
    let user = std::env::var("BASEX_USER").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("BASEX_ADMIN_PASSWORD").unwrap_or_else(|_| {
        eprintln!("BASEX_ADMIN_PASSWORD is not set");
        std::process::exit(1);
    });
    let preferred_username = std::env::var("APPLICATION_PREFERRED_USERNAME").unwrap_or_else(|_| {
        eprintln!("APPLICATION_PREFERRED_USERNAME is not set");
        std::process::exit(1);
    });
    let base_url =
        std::env::var("BASE_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());

    let mut config = Config {
        basex_url,
        basex_user: user,
        basex_password: password,
        preferred_username,
        base_url,
        application_private_key_pem: None,
    };
    config.application_private_key_pem = Some(load_or_create_application_key(&config).await);

    let app = router(config);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("bind 0.0.0.0:3000");
    axum::serve(listener, app).await.expect("serve");
}
