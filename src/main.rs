use actix_web::{
    guard::{self, Guard, GuardContext},
    web, App, HttpRequest, HttpServer,
};

struct HasHeader {
    key: &'static str,
}

impl Guard for HasHeader {
    fn check(&self, ctx: &GuardContext<'_>) -> bool {
        ctx.head().headers().contains_key(self.key)
    }
}

async fn echo_header(req: HttpRequest) -> String {
    req.headers()
        .get("X-Custom-Header")
        .and_then(|val| val.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().service(
            web::scope("/")
                .guard(guard::Get())
                .guard(HasHeader {
                    key: "X-Custom-Header",
                })
                .route("", web::to(echo_header)),
        )
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}