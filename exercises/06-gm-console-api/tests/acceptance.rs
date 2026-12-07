//! Acceptance tests for exercise 06. Do not edit: these are the spec.
//! Each test builds a fresh app (fixture shards + in-memory SQLite) and calls it
//! in-process, without opening a socket.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use shardwatch::{build_app, Config};
use tower::ServiceExt;

async fn app() -> Router {
    let config = Config {
        data_dir: format!("{}/../tests/fixtures/shards", env!("CARGO_MANIFEST_DIR")).into(),
        database_url: "sqlite::memory:".into(),
    };
    build_app(config).await.expect("app builds")
}

async fn call(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(v) => {
            req = req.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let value = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) };
    (status, value)
}

async fn get(app: &Router, uri: &str) -> (StatusCode, Value) {
    call(app, Method::GET, uri, None).await
}

fn names(v: &Value) -> Vec<&str> {
    v.as_array().expect("array").iter().map(|p| p["name"].as_str().unwrap()).collect()
}

// ---------------------------------------------------------------- basics

#[tokio::test]
async fn health() {
    let app = app().await;
    let (status, body) = get(&app, "/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"status": "ok", "players": 6, "events": 15}));
}

#[tokio::test]
async fn unknown_route_is_404() {
    let app = app().await;
    assert_eq!(get(&app, "/teleport").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn bad_data_dir_fails_to_build() {
    let config = Config { data_dir: "/definitely/not/here".into(), database_url: "sqlite::memory:".into() };
    assert!(build_app(config).await.is_err());
}

// ---------------------------------------------------------------- players

#[tokio::test]
async fn players_default_sort_is_gold_desc() {
    let app = app().await;
    let (status, body) = get(&app, "/players").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body), ["Eve", "Dee", "Fay", "Ash", "Bo", "Cy"]);
    assert_eq!(body[0], json!({"name": "Eve", "gold": 4600, "zone": null, "online": true, "event_count": 2}));
}

#[tokio::test]
async fn players_filters_sort_and_limit() {
    let app = app().await;
    assert_eq!(names(&get(&app, "/players?sort=name").await.1), ["Ash", "Bo", "Cy", "Dee", "Eve", "Fay"]);
    assert_eq!(names(&get(&app, "/players?online=false").await.1), ["Fay"]);
    assert_eq!(names(&get(&app, "/players?min_gold=1000&sort=name").await.1), ["Dee", "Eve", "Fay"]);
    assert_eq!(names(&get(&app, "/players?limit=2").await.1), ["Eve", "Dee"]);
    assert_eq!(names(&get(&app, "/players?online=true&min_gold=500&limit=1").await.1), ["Eve"]);
}

#[tokio::test]
async fn players_rejects_bad_queries() {
    let app = app().await;
    let (status, body) = get(&app, "/players?limit=0").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().is_some_and(|e| e.contains("limit")), "got {body}");
    assert_eq!(get(&app, "/players?limit=501").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(get(&app, "/players?min_gold=lots").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(get(&app, "/players?sort=vibes").await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn single_player() {
    let app = app().await;
    let (status, body) = get(&app, "/players/Ash").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"name": "Ash", "gold": 990, "zone": null, "online": true, "event_count": 4}));

    let (status, body) = get(&app, "/players/Nobody").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].as_str().is_some_and(|e| e.contains("Nobody")), "got {body}");
}

// ---------------------------------------------------------------- analysis

#[tokio::test]
async fn alerts_and_filters() {
    let app = app().await;
    let (status, all) = get(&app, "/alerts").await;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<(String, String, u64, String)> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["detector"].as_str().unwrap().into(),
                a["player"].as_str().unwrap().into(),
                a["tick"].as_u64().unwrap(),
                a["severity"].as_str().unwrap().into(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("large_trade".to_string(), "Dee".to_string(), 4, "high".to_string()),
            ("velocity".into(), "Eve".into(), 4, "medium".into()),
            ("large_trade".into(), "Dee".into(), 6, "medium".into()),
        ]
    );
    assert!(all[0]["detail"].is_string());
    assert_eq!(get(&app, "/alerts?min_severity=high").await.1.as_array().unwrap().len(), 1);
    assert_eq!(get(&app, "/alerts?player=Eve").await.1.as_array().unwrap().len(), 1);
    assert_eq!(get(&app, "/alerts?min_severity=critical").await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn mismatches() {
    let app = app().await;
    let (status, body) = get(&app, "/mismatches").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!([{
            "player": "Ash", "tick": 8, "shard": 2, "from_shard": 1, "snapshot_tick": 3,
            "carried": 1000, "expected": 600, "duped": 400
        }])
    );
}

#[tokio::test]
async fn gold_supply() {
    let app = app().await;
    let (status, body) = get(&app, "/economy/supply").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!([{"tick": 0, "total_gold": 990 + 505 + 60 + 2400 + 4600 + 2100}]));
}

// ---------------------------------------------------------------- cases

#[tokio::test]
async fn case_lifecycle() {
    let app = app().await;
    assert_eq!(get(&app, "/cases").await.1, json!([]));

    let (status, created) =
        call(&app, Method::POST, "/cases", Some(json!({"player": "Ash", "note": "handoff dupe?"}))).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_i64().expect("numeric id");
    assert_eq!(created["player"], "Ash");
    assert_eq!(created["note"], "handoff dupe?");
    assert_eq!(created["status"], "open");
    assert!(created["created_at"].as_i64().is_some_and(|t| t > 1_600_000_000), "unix seconds");

    let (status, fetched) = get(&app, &format!("/cases/{id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched, created);

    let (status, updated) =
        call(&app, Method::PATCH, &format!("/cases/{id}"), Some(json!({"status": "investigating"}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["status"], "investigating");
    assert_eq!(updated["note"], "handoff dupe?", "note is unchanged when not sent");

    let (_, updated) = call(
        &app,
        Method::PATCH,
        &format!("/cases/{id}"),
        Some(json!({"status": "closed", "note": "banned. gold rolled back"})),
    )
    .await;
    assert_eq!(updated["status"], "closed");
    assert_eq!(updated["note"], "banned. gold rolled back");

    call(&app, Method::POST, "/cases", Some(json!({"player": "Eve", "note": ""}))).await;
    let all = get(&app, "/cases").await.1;
    let players: Vec<&str> = all.as_array().unwrap().iter().map(|c| c["player"].as_str().unwrap()).collect();
    assert_eq!(players, ["Ash", "Eve"], "ordered by id");
    let open = get(&app, "/cases?status=open").await.1;
    assert_eq!(open.as_array().unwrap().len(), 1);
    assert_eq!(open[0]["player"], "Eve");
}

#[tokio::test]
async fn case_errors() {
    let app = app().await;
    let (status, body) = call(&app, Method::POST, "/cases", Some(json!({"player": "Nobody", "note": "x"}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].is_string());

    assert_eq!(get(&app, "/cases/999").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/cases/abc").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(
        call(&app, Method::PATCH, "/cases/999", Some(json!({"status": "closed"}))).await.0,
        StatusCode::NOT_FOUND
    );

    // missing field / invalid enum value -> 422 (axum's Json rejection)
    assert_eq!(
        call(&app, Method::POST, "/cases", Some(json!({"note": "who?"}))).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let (_, created) = call(&app, Method::POST, "/cases", Some(json!({"player": "Bo", "note": ""}))).await;
    let id = created["id"].as_i64().unwrap();
    assert_eq!(
        call(&app, Method::PATCH, &format!("/cases/{id}"), Some(json!({"status": "vibing"}))).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
