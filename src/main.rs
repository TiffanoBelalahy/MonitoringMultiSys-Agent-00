mod monitoring;
mod api;

use axum::Router;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app: Router = api::routes();

    let addr = SocketAddr::from(([0, 0, 0, 0], 9100));
    println!("Agent running on http://{}", addr);

    axum::serve(
        tokio::net::TcpListener::bind(addr).await.unwrap(),
        app
    )
    .await
    .unwrap();
}

