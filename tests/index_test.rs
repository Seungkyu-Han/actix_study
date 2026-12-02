#[cfg(test)]
mod tests {
    use actix_web::{App, http::header::ContentType, test};

    #[actix_web::test]
    async fn test_index_get() {
        let app = test::init_service(App::new().service(actix_study::index)).await;
        let req = test::TestRequest::default()
            .insert_header(ContentType::plaintext())
            .to_request();

        let response = test::call_service(&app, req).await;

        assert!(response.status().is_success())
    }

    #[actix_web::test]
    async fn test_index_post() {
        let app = test::init_service(App::new().service(actix_study::index)).await;
        let req = test::TestRequest::post().uri("/").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_client_error());
    }
}
