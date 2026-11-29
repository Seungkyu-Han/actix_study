use actix_web::{web, App, HttpServer};
use std::sync::Mutex; // Cell 제거, Mutex 사용

struct AppStateWithCounter {
    counter: Mutex<i32>,
}

async fn index(data: web::Data<AppStateWithCounter>) -> String {
    let mut counter = data.counter.lock().unwrap();
    *counter += 1;

    let thread_id = std::thread::current().id();
    format!("Thread: {thread_id:?} | Request number: {counter}")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 클로저 바깥에서 한 번만 생성 (전역 공유)
    let counter = web::Data::new(AppStateWithCounter {
        counter: Mutex::new(0),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(counter.clone())
            .route("/", web::get().to(index))
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}