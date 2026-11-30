use actix_web::{App, HttpServer, error, get};
use actix_web::http::StatusCode;
use derive_more::derive::{Display, Error};

#[derive(Debug, Display, Error)]
#[display("my error : {name}")]
struct MyError {
    name: &'static str,
}

impl error::ResponseError for MyError {
    fn status_code(&self) -> StatusCode {
        StatusCode::BAD_REQUEST
    }
}

#[get("/")]
async fn index() -> Result<&'static str, MyError> {
    Err(MyError{name: "test"})
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
