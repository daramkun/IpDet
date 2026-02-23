mod db;
mod download;
mod handler;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use db::{AsnDb, CountryDb};
use download::{DbKind, ensure_csv};

pub struct AppState {
    pub asn_db: AsnDb,
    pub country_db: CountryDb,
}

#[tokio::main]
async fn main() {
    let data_dir = std::env::var("DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"));

    println!("Ensuring DB-IP databases are present...");
    let asn_path = ensure_csv(&data_dir, DbKind::Asn).await
        .expect("Failed to obtain ASN CSV");
    let country_path = ensure_csv(&data_dir, DbKind::Country).await
        .expect("Failed to obtain Country CSV");

    println!("Loading ASN database from {:?}...", asn_path);
    let asn_db = AsnDb::load(&asn_path).expect("Failed to load ASN CSV");

    println!("Loading Country database from {:?}...", country_path);
    let country_db = CountryDb::load(&country_path).expect("Failed to load Country CSV");

    println!("Databases loaded.");

    let state = Arc::new(AppState { asn_db, country_db });

    let app = Router::new()
        .route("/", get(handler::index))
        .route("/api/ip", get(handler::api_ip))
        .with_state(state)
        .into_make_service_with_connect_info::<SocketAddr>();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
