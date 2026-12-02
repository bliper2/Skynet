use axum::{
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, Document},
    Client, Database,
};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use ulid::Ulid;

#[derive(Clone)]
struct App {
    db: Database,
    key: String,
}
type Result<T> = std::result::Result<T, StatusCode>;
fn db_error(e: mongodb::error::Error) -> StatusCode {
    eprintln!("Database request failed: {e}");
    StatusCode::INTERNAL_SERVER_ERROR
}

async fn authorize(
    State(s): State<App>,
    headers: HeaderMap,
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let token = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    if !bool::from(s.key.as_bytes().ct_eq(token.as_bytes())) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(req).await
}

#[derive(Serialize)]
struct Member {
    id: String,
    username: String,
    registered: String,
    since: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct DateValue {
    since: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Notice {
    text: String,
}
#[derive(Serialize)]
struct Invite {
    code: String,
}

fn registered(id: &str) -> Result<String> {
    let id = Ulid::from_string(id).map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(DateTime::from_timestamp_millis(id.timestamp_ms() as i64)
        .ok_or(StatusCode::BAD_REQUEST)?
        .date_naive()
        .to_string())
}
fn valid_date(s: &str, today: NaiveDate) -> bool {
    s.len() == 10
        && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok_and(|d| {
            d.to_string() == s && d <= today && d >= NaiveDate::from_ymd_opt(1, 1, 1).unwrap()
        })
}

async fn members(State(s): State<App>) -> Result<Json<Vec<Member>>> {
    let mut cursor =
        s.db.collection::<Document>("users")
            .find(doc! {"bot": {"$exists":false}})
            .projection(doc! {"username":1,"skynet_since":1})
            .sort(doc! {"username":1})
            .await
            .map_err(db_error)?;
    let mut members = Vec::new();
    while let Some(u) = cursor.try_next().await.map_err(db_error)? {
        let id = u
            .get_str("_id")
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        if let Ok(date) = registered(id) {
            members.push(Member {
                id: id.into(),
                username: u.get_str("username").unwrap_or("").into(),
                registered: date,
                since: u.get_str("skynet_since").ok().map(String::from),
            });
        }
    }
    Ok(Json(members))
}

async fn member_date(State(s): State<App>, Path(id): Path<String>) -> Result<Json<DateValue>> {
    registered(&id)?;
    let user =
        s.db.collection::<Document>("users")
            .find_one(doc! {"_id":id})
            .projection(doc! {"skynet_since":1})
            .await
            .map_err(db_error)?
            .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(DateValue {
        since: user.get_str("skynet_since").ok().map(String::from),
    }))
}

async fn change_date(
    State(s): State<App>,
    Path(id): Path<String>,
    Json(value): Json<DateValue>,
) -> Result<StatusCode> {
    registered(&id)?;
    let update = match value.since {
        Some(date) if valid_date(&date, Utc::now().date_naive()) => {
            doc! {"$set":{"skynet_since":date}}
        }
        Some(_) => return Err(StatusCode::UNPROCESSABLE_ENTITY),
        None => doc! {"$unset":{"skynet_since":""}},
    };
    let result =
        s.db.collection::<Document>("users")
            .update_one(doc! {"_id":id,"bot":{"$exists":false}}, update)
            .await
            .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn issue_invite(State(s): State<App>) -> Result<Json<Invite>> {
    let mut bytes = [0; 16];
    OsRng.fill_bytes(&mut bytes);
    let code: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    s.db.collection::<Document>("account_invites")
        .insert_one(doc! {"_id":&code})
        .await
        .map_err(db_error)?;
    Ok(Json(Invite { code }))
}

async fn notice(State(s): State<App>) -> Result<Json<Notice>> {
    let entry =
        s.db.collection::<Document>("skynet_site")
            .find_one(doc! {"_id":"notice"})
            .await
            .map_err(db_error)?;
    Ok(Json(Notice {
        text: entry
            .and_then(|d| d.get_str("text").ok().map(String::from))
            .unwrap_or_default(),
    }))
}
async fn change_notice(State(s): State<App>, Json(value): Json<Notice>) -> Result<StatusCode> {
    let v = value.text.trim();
    if v.chars().count() > 240 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    s.db.collection::<Document>("skynet_site")
        .update_one(doc! {"_id":"notice"}, doc! {"$set":{"text":v}})
        .upsert(true)
        .await
        .map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let key = std::env::var("SKYNET_ADMIN_KEY")?;
    if key.len() < 32 {
        return Err("Missing host key".into());
    }
    let app = App {
        db: Client::with_uri_str("mongodb://database")
            .await?
            .database("revolt"),
        key,
    };
    let controls = Router::new()
        .route("/members", get(members))
        .route("/members/{id}", put(change_date))
        .route("/invite", post(issue_invite))
        .route("/notice", put(change_notice))
        .route_layer(middleware::from_fn_with_state(app.clone(), authorize));
    let routes = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../public/index.html")) }),
        )
        .route(
            "/admin.js",
            get(|| async {
                (
                    [("Content-Type", "text/javascript")],
                    include_str!("../public/admin.js"),
                )
            }),
        )
        .route(
            "/admin.css",
            get(|| async {
                (
                    [("Content-Type", "text/css")],
                    include_str!("../public/admin.css"),
                )
            }),
        )
        .nest("/control", controls)
        .route("/skynet/members/{id}", get(member_date))
        .route("/skynet/notice", get(notice))
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::map_response(|mut r: Response| async move {
            r.headers_mut()
                .insert("cache-control", "no-store".parse().unwrap());
            r.headers_mut().insert(
                "content-security-policy",
                "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
                    .parse()
                    .unwrap(),
            );
            r.headers_mut()
                .insert("x-content-type-options", "nosniff".parse().unwrap());
            r
        }))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8477").await?;
    axum::serve(listener, routes).await?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_dates() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        assert!(valid_date("2015-07-04", today));
        assert!(!valid_date("2027-01-01", today));
        assert!(!valid_date("2015-02-29", today));
        assert!(!valid_date("2015-1-01", today));
        assert!(registered("not-a-member").is_err());
    }
}
