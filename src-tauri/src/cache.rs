use crate::errors::CACHE_ERROR;
use crate::request::RequestKind::{Documents, Photo, Schedule, StudentInfo, Tests};
use crate::request::{Request, RequestKind};
use crate::session::{fetch, ClipClient};
use crate::utils::decode_clip_text;
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{DateTime, Duration, Utc};
use keyring::Entry;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

const DB_NAME: &str = "cache.db";
const CACHE_SCHEMA: &str = "
    DROP TABLE IF EXISTS html_cache;
    CREATE TABLE IF NOT EXISTS response_cache (
        method TEXT NOT NULL,
        url TEXT NOT NULL,
        body BLOB NOT NULL,
        html TEXT NOT NULL,
        updated_at TEXT NOT NULL,
        PRIMARY KEY (method, url, body)
    );";
pub const APP_NAME: &str = "flip";

struct CacheEntry {
    html: String,
    updated_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct CacheHandler {
    db: Arc<Mutex<Connection>>,
}

impl CacheHandler {
    pub fn new(conn: Connection) -> Self {
        Self {
            db: Arc::new(Mutex::new(conn)),
        }
    }

    // Sends the request, stores the response in the cache, and returns it.
    pub async fn put(&self, request: &Request, client: &ClipClient) -> Result<String, String> {
        let now = Utc::now();
        let html_bytes = fetch(client, request).await?;
        // Photos are binary: store them base64-encoded so they survive as TEXT.
        let html = match request.kind {
            RequestKind::Photo => STANDARD.encode(&html_bytes),
            _ => decode_clip_text(&html_bytes),
        };

        let db = self.db.lock().await;
        let result = db.execute(
            "INSERT INTO response_cache (method, url, body, html, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(method, url, body) DO UPDATE SET
                html = excluded.html,
                updated_at = excluded.updated_at",
            params![
                request.method.as_str(),
                request.url,
                request.body_bytes(),
                html,
                now
            ],
        );

        match result {
            Ok(_) => Ok(html),
            Err(e) => {
                log::warn!("Failed to update cache with {request}: {e}");
                Err(CACHE_ERROR.to_string())
            }
        }
    }

    pub async fn reset(&self) -> Result<(), String> {
        let db = self.db.lock().await;
        db.execute("DELETE FROM response_cache", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // Returns the cached response if fresh, otherwise sends the request and updates the cache.
    pub async fn get(&self, request: &Request, client: &ClipClient) -> Result<String, String> {
        let result = self
            .db
            .lock()
            .await
            .query_row(
                "SELECT html, updated_at FROM response_cache
                 WHERE method = ?1 AND url = ?2 AND body = ?3",
                params![request.method.as_str(), request.url, request.body_bytes()],
                |row| {
                    Ok(CacheEntry {
                        html: row.get(0)?,
                        updated_at: row.get(1)?,
                    })
                },
            )
            .optional();

        match result {
            Err(e) => {
                log::warn!("Failed to read cache for {request}: {e}");
                Err(CACHE_ERROR.to_string())
            }
            Ok(None) => {
                let html = self.put(request, client).await?;

                Ok(html)
            }
            Ok(Some(entry)) => {
                let now = Utc::now();
                let elapsed = now - entry.updated_at;
                let duration = cache_duration(request.kind);

                if elapsed > duration {
                    let html = self.put(request, client).await?;
                    return Ok(html);
                }

                Ok(entry.html)
            }
        }
    }
}

fn cache_duration(kind: RequestKind) -> Duration {
    match kind {
        StudentInfo => Duration::days(7),
        Photo => Duration::days(7),
        // Never cached (see list_files); a cached copy would always be stale.
        Documents => Duration::zero(),
        Schedule | Tests => Duration::days(1),
    }
}

pub fn setup_cache(app: &mut tauri::App) -> Result<(), Box<dyn Error>> {
    let data_dir = app.path().app_local_data_dir()?;

    fs::create_dir_all(&data_dir)?;

    let db_path = data_dir.join(DB_NAME);
    let key = get_or_create_db_key()?;
    app.manage(CacheHandler::new(open_or_recreate(&db_path, &key)?));
    Ok(())
}

// The cache is disposable: if it can't be opened (e.g. the key was lost), start a fresh one.
fn open_or_recreate(db_path: &Path, key: &str) -> rusqlite::Result<Connection> {
    open_db(db_path, key).or_else(|_| {
        // open_db has dropped its connection, so Windows lets us delete the file.
        let _ = fs::remove_file(db_path);
        open_db(db_path, key)
    })
}

fn open_db(db_path: &Path, key: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.pragma_update(None, "key", key)?;
    conn.execute_batch(CACHE_SCHEMA)?;
    Ok(conn)
}

fn get_or_create_db_key() -> Result<String, Box<dyn Error>> {
    let entry = Entry::new(APP_NAME, "db-encryption-key")?;

    match entry.get_password() {
        Ok(key) => Ok(key),
        Err(keyring::Error::NoEntry) => {
            let key = generate_random_key();
            entry.set_password(&key)?;
            Ok(key)
        }
        Err(e) => Err(e.into()),
    }
}

// Random 32 byte string
fn generate_random_key() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::{Mock, Server};
    use reqwest::Client;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn client() -> ClipClient {
        ClipClient::new(Client::new(), "")
    }

    fn setup_cache() -> CacheHandler {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(CACHE_SCHEMA).unwrap();
        CacheHandler::new(conn)
    }

    fn get_request(server: &Server, path: &str) -> Request {
        Request::get(Schedule, format!("{}{path}", server.url()))
    }

    fn post_request(server: &Server, path: &str, body: &str) -> Request {
        Request::post(
            Schedule,
            format!("{}{path}", server.url()),
            body.as_bytes().to_vec(),
        )
    }

    fn mock_html_endpoint(server: &mut Server, path: &str, body: &str) -> Mock {
        server.mock("GET", path).with_body(body).create()
    }

    async fn rows(cache: &CacheHandler) -> i64 {
        cache
            .db
            .lock()
            .await
            .query_row("SELECT COUNT(*) FROM response_cache", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn open_or_recreate_recovers_from_wrong_key() {
        let path = std::env::temp_dir().join(format!("flip-test-{}.db", generate_random_key()));
        let conn = open_or_recreate(&path, "key-a").unwrap();
        conn.execute(
            "INSERT INTO response_cache VALUES ('GET', 'u', x'', 'h', 't')",
            [],
        )
        .unwrap();
        drop(conn);

        // Lost key: the old file is unreadable, so a fresh empty cache replaces it.
        let conn = open_or_recreate(&path, "key-b").unwrap();
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM response_cache", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0);
        drop(conn);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn opening_drops_the_old_url_only_table() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE html_cache (url TEXT PRIMARY KEY, html TEXT NOT NULL, updated_at TEXT NOT NULL);
             INSERT INTO html_cache VALUES ('u', 'h', 't');",
        )
        .unwrap();

        conn.execute_batch(CACHE_SCHEMA).unwrap();

        let old_tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'html_cache'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(old_tables, 0);
    }

    #[tokio::test]
    async fn get_inserts_into_cache_on_miss() {
        let mut server = Server::new_async().await;
        let mock = mock_html_endpoint(&mut server, "/page", "<html>hello</html>");

        let cache = setup_cache();
        let request = get_request(&server, "/page");

        let result = cache.get(&request, &client()).await.unwrap();
        assert_eq!(result, "<html>hello</html>");
        mock.assert();
        assert_eq!(rows(&cache).await, 1);
    }

    #[tokio::test]
    async fn get_returns_cached_html_without_fetching() {
        let mut server = Server::new_async().await;
        let mock = mock_html_endpoint(&mut server, "/page", "<html>first</html>");

        let cache = setup_cache();
        let client = client();
        let request = get_request(&server, "/page");

        // First call populates cache
        cache.get(&request, &client).await.unwrap();
        mock.assert();

        // Second call should not hit the server
        let mock2 = server
            .mock("GET", "/page")
            .with_body("second")
            .expect(0)
            .create();
        let result = cache.get(&request, &client).await.unwrap();
        assert_eq!(result, "<html>first</html>");
        mock2.assert();
    }

    #[tokio::test]
    async fn get_refreshes_cache_when_expired() {
        let cache = setup_cache();
        let client = client();

        let mut server = Server::new_async().await;
        let request = get_request(&server, "/page");

        let stale_time = Utc::now() - cache_duration(request.kind) - Duration::minutes(1);
        cache
            .db
            .lock()
            .await
            .execute(
                "INSERT INTO response_cache (method, url, body, html, updated_at)
                 VALUES ('GET', ?1, x'', ?2, ?3)",
                params![request.url, "<html>old</html>", stale_time],
            )
            .unwrap();

        let mock = mock_html_endpoint(&mut server, "/page", "<html>refreshed</html>");

        let result = cache.get(&request, &client).await.unwrap();
        assert_eq!(result, "<html>refreshed</html>");
        mock.assert();
    }

    #[tokio::test]
    async fn posts_are_cached_by_their_body() {
        let mut server = Server::new_async().await;
        let age_20 = server
            .mock("POST", "/page")
            .match_body("age=20")
            .with_body("<html>twenty</html>")
            .expect(1)
            .create();
        let age_30 = server
            .mock("POST", "/page")
            .match_body("age=30")
            .with_body("<html>thirty</html>")
            .expect(1)
            .create();

        let cache = setup_cache();
        let client = client();
        let twenty = post_request(&server, "/page", "age=20");
        let thirty = post_request(&server, "/page", "age=30");

        // Same URL, different bodies: two entries, and each is served from the cache after.
        for _ in 0..2 {
            assert_eq!(
                cache.get(&twenty, &client).await.unwrap(),
                "<html>twenty</html>"
            );
            assert_eq!(
                cache.get(&thirty, &client).await.unwrap(),
                "<html>thirty</html>"
            );
        }
        age_20.assert();
        age_30.assert();
        assert_eq!(rows(&cache).await, 2);
    }

    #[tokio::test]
    async fn a_get_and_a_post_to_the_same_url_are_cached_apart() {
        let mut server = Server::new_async().await;
        let _get = server.mock("GET", "/page").with_body("got").create();
        let _post = server.mock("POST", "/page").with_body("posted").create();

        let cache = setup_cache();
        let client = client();

        let got = cache.get(&get_request(&server, "/page"), &client).await;
        let posted = cache
            .get(&post_request(&server, "/page", ""), &client)
            .await;

        assert_eq!(got.unwrap(), "got");
        assert_eq!(posted.unwrap(), "posted");
        assert_eq!(rows(&cache).await, 2);
    }

    #[tokio::test]
    async fn reset_empties_the_cache() {
        let mut server = Server::new_async().await;
        let _m = mock_html_endpoint(&mut server, "/page", "<html>hi</html>");
        let cache = setup_cache();
        let request = Request::get(StudentInfo, format!("{}/page", server.url()));
        cache.put(&request, &client()).await.unwrap();

        cache.reset().await.unwrap();

        assert_eq!(rows(&cache).await, 0);
    }

    #[tokio::test]
    async fn put_returns_error_on_http_failure() {
        let mut server = Server::new_async().await;
        let mock = server.mock("GET", "/fail").with_status(500).create();

        let cache = setup_cache();
        let request = get_request(&server, "/fail");

        let result = cache.put(&request, &client()).await;
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "clip_http_error|500");
        mock.assert();
    }

    #[tokio::test]
    async fn put_upserts_on_duplicate_request() {
        let served = Arc::new(AtomicUsize::new(0));
        let counter = served.clone();
        let mut server = Server::new_async().await;
        let _m = server
            .mock("GET", "/page")
            .with_body_from_request(move |_| {
                format!(
                    "<html>v{}</html>",
                    counter.fetch_add(1, Ordering::SeqCst) + 1
                )
                .into_bytes()
            })
            .create();

        let cache = setup_cache();
        let client = client();
        let request = get_request(&server, "/page");

        assert_eq!(
            cache.put(&request, &client).await.unwrap(),
            "<html>v1</html>"
        );
        assert_eq!(
            cache.put(&request, &client).await.unwrap(),
            "<html>v2</html>"
        );
        assert_eq!(rows(&cache).await, 1);
    }
}
