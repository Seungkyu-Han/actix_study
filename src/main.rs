use std::{fs::File, io::BufReader};

use actix_web::{App, HttpRequest, HttpServer, Responder, web};

async fn index(_req: HttpRequest) -> impl Responder {
    "Hello TLS World!"
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .unwrap();

    let mut certs_file = BufReader::new(File::open("cert.pem")?);
    let mut key_file = BufReader::new(File::open("key.pem")?);

    // 인증서와 개인키 로드
    let tls_certs = rustls_pemfile::certs(&mut certs_file)
        .collect::<Result<Vec<_>, _>>()?;
    let tls_key = rustls_pemfile::pkcs8_private_keys(&mut key_file)
        .next()
        .unwrap()?;

    // TLS 설정 구성
    let tls_config = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(tls_certs, rustls::pki_types::PrivateKeyDer::Pkcs8(tls_key))
        .unwrap();

    // 수정된 부분: .bind 대신 .bind_rustls_0_23 사용 및 ? 연산자 추가
    HttpServer::new(|| App::new().route("/", web::get().to(index)))
        .bind_rustls_0_23(("127.0.0.1", 8080), tls_config)?
        .run()
        .await
}