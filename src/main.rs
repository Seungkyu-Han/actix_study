use actix_web::{App, HttpServer};
use actix_study::index; // Cargo.toml의 [package] name 사용

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}