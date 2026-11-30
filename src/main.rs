use actix_web::error::ErrorBadRequest;
use actix_web::{App, HttpServer, get};

#[get("/")]
async fn index() -> actix_web::Result<String> {
    // let result = Err(MyError{name: "test error"});

    // result.map_err(|err| error::ErrorBadRequest(err.name))
    Err(ErrorBadRequest("hello"))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
