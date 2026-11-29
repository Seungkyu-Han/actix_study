use actix_web::{web, App, HttpServer, Responder};

async fn hello_world() -> impl Responder {
    "Hello, world!"
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().service(
            // prefixes all resources and routes attached to it...
            web::scope("/app")
                // ...so this handles requests for `GET /app/index.html`
                .route("/hello", web::get().to(hello_world)),
        )
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}