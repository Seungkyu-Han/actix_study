use actix_web::{App, HttpServer, Result, post, web};
use serde::Deserialize;

#[derive(Deserialize)]
struct FormData {
    username: String,
}

/// extract form data using serde
/// this handler gets called only if the content type is *x-www-form-urlencoded*
/// and the content of the request could be deserialized to a `FormData` struct
#[post("/")]
async fn index(form: Option<web::Form<FormData>>) -> Result<String> {
    Ok(format!(
        "Welcome {}!",
        if form.is_some() {
            form.unwrap().username.clone()
        } else {
            "unknown".to_string()
        }
    ))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
