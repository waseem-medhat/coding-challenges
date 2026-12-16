//! Coding Challenges - Load Balancer
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-load-balancer/>
//! - Status: **in progress**

use axum::{Router, extract::Request, routing::any};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", any(handle_request));

    println!("LB listening on port 80");
    let listener = TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handle_request(request: Request) {
    println!("{request:?}");
}
