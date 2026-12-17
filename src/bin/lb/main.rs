//! Coding Challenges - Load Balancer
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-load-balancer/>
//! - Status: **in progress**

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    response::Response,
    routing::any,
};
use http::StatusCode;
use tokio::net::TcpListener;

const TEST_PORTS: [u16; 3] = [8080, 8081, 8082];

struct AppState {
    req_agent: ureq::Agent,
    seq: Arc<Mutex<usize>>,
}

impl AppState {
    fn get_port(&self) -> u16 {
        let mut seq = self.seq.lock().unwrap();
        let port = TEST_PORTS[*seq];
        *seq = (*seq + 1) % TEST_PORTS.len();
        port
    }
}

#[tokio::main]
async fn main() {
    let req_agent_config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .build();

    let state = Arc::new(AppState {
        req_agent: req_agent_config.into(),
        seq: Arc::new(Mutex::new(0)),
    });

    let app = Router::new()
        .route("/", any(handle_forward))
        .with_state(state);

    println!("LB listening on port 80");
    let listener = TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handle_forward(
    State(state): State<Arc<AppState>>,
    req: Request,
) -> Result<Response, StatusCode> {
    let port = state.get_port();
    let fw_uri = format!("http://{}:{port}{}", get_host(&req), req.uri());
    println!("Forwarding request to {fw_uri}");

    let fw_req = http::Request::builder()
        .method(req.method())
        .uri(fw_uri)
        .body(())
        .unwrap();

    let (parts, mut body) = state.req_agent.run(fw_req).unwrap().into_parts();
    let body_bytes = body.read_to_vec().unwrap();
    let mut resp = Response::new(Body::from(body_bytes));
    *resp.status_mut() = parts.status;
    *resp.headers_mut() = parts.headers;

    Ok(resp)
}

fn get_host(req: &Request) -> String {
    match req.headers().get("host") {
        None => String::new(),
        Some(host_val) => match host_val.to_str() {
            Err(_) => String::new(),
            Ok(host_str) => String::from(host_str),
        },
    }
}
