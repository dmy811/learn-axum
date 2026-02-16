use std::time::Instant;

use axum::{extract::Request, middleware::Next, response::Response};

pub async fn middleware_satu(req: Request, next: Next) -> Response {
    println!("midleware satu");
    let response = next.run(req).await;
    response
}

pub async fn middleware_dua(req: Request, next: Next) -> Response {
    let current = Instant::now();
    println!("midleware dua");
    let mut response = next.run(req).await;
    let elapsed = format!("latency: {:?}", current.elapsed());
    response.headers_mut().insert("x-response-time", elapsed.parse().unwrap());
    response
}