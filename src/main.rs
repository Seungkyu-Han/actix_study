use actix_web::{App, HttpServer, Result, get, web};
use serde::Deserialize;

#[derive(Deserialize)]
struct Info {
    username: String,
}

#[get("/{username}/{id}/index.html")]
async fn index(path_info: web::Path<Info>) -> Result<String> {
    Ok(format!("Welcome: {}!", path_info.username))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
