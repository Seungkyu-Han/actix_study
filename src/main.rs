use actix_web::{App, HttpServer, get, web};

#[get("/show")]
async fn show_users() -> String {
    "users".to_string()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(move || {
        let scope = web::scope("/users").service(show_users);
        App::new().service(scope)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
