//! Shared test support for the API crate: boot the real router against an
//! in-memory repository and drive it with `tower::ServiceExt::oneshot`.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use okpcb_api::app;
use okpcb_api::state::AppState;
use okpcb_contracts::catalog::Catalog;
use okpcb_contracts::validators::Validators;
use okpcb_persistence::{ProjectIdGenerator, Repository};

/// Deterministic project IDs.
pub struct FixedIds(pub AtomicU64);

impl ProjectIdGenerator for FixedIds {
    fn generate(&self) -> String {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        format!("proj_{n:06}")
    }
}

pub fn validators() -> Arc<Validators> {
    let catalog = Catalog::load().expect("catalog");
    Arc::new(Validators::load(&catalog).expect("validators"))
}

pub fn test_app() -> (Router, Arc<Repository>) {
    let validators = validators();
    let repo = Arc::new(
        Repository::open_in_memory(validators.clone())
            .expect("open")
            .with_id_generator(FixedIds(AtomicU64::new(0))),
    );
    let state = AppState::new(repo.clone(), validators);
    (app(state), repo)
}

pub struct Response {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Response {
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).expect("response is JSON")
    }

    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .get(name)
            .map(|v| v.to_str().expect("ascii header").to_string())
    }
}

pub async fn send(router: Router, method: Method, uri: &str, body: Option<&str>) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    let request = builder
        .body(Body::from(body.unwrap_or_default().to_string()))
        .expect("valid request");

    let response = router.oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    Response {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).to_string(),
    }
}

pub async fn get(router: Router, uri: &str) -> Response {
    send(router, Method::GET, uri, None).await
}

pub async fn post(router: Router, uri: &str, body: &str) -> Response {
    send(router, Method::POST, uri, Some(body)).await
}

pub async fn delete(router: Router, uri: &str) -> Response {
    send(router, Method::DELETE, uri, None).await
}
