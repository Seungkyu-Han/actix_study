use std::time::Duration;
use actix_web::{get, rt::time::sleep, web, App, Error, HttpResponse, HttpServer};
use futures::stream::unfold;

#[get("/stream")]
async fn stream() -> HttpResponse {
    // 1초마다 "Hello\n"을 생성하는 무한 비동기 스트림
    let body = unfold((), |_| async {
        sleep(Duration::from_secs(1)).await;
        Some((Ok::<_, Error>(web::Bytes::from_static(b"Hello\n")), ()))
    });

    HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .streaming(body)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(stream))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}