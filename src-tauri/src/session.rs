use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{header::CONTENT_TYPE, Client, ClientBuilder};
use reqwest_cookie_store::{CookieStore, CookieStoreMutex};
use tauri::State;

use crate::commands::{load_credentials, post_login};
use crate::constants::USER_AGENT;
use crate::errors::{
    http_error, is_raides_redirect, net_error, RAIDES_REQUIRED, SESSION_EXPIRED, UNKNOWN_STUDENT,
};
use crate::request::Request;
use crate::AppState;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Longest wait for the next bytes of a response: a slow download that keeps moving is fine,
/// a CLIP that stops answering is not.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// What CLIP's forms send, and so what a request body is.
const FORM_CONTENT_TYPE: &str = "application/x-www-form-urlencoded";

/// A fresh client with its own cookie jar, for one CLIP login.
pub fn new_http_client() -> Result<Client, String> {
    client_builder().build().map_err(|e| e.to_string())
}

fn client_builder() -> ClientBuilder {
    Client::builder()
        .cookie_provider(Arc::new(CookieStoreMutex::new(CookieStore::default())))
        .user_agent(USER_AGENT)
        .redirect(Policy::limited(10))
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
}

/// An HTTP client logged into CLIP, and the user it is logged in as.
#[derive(Clone)]
pub struct ClipClient {
    pub http: Client,
    pub username: String,
    /// Held while logging back in, so requests that find the session expired at the
    /// same time log in once between them.
    relogin: Arc<tokio::sync::Mutex<()>>,
}

impl ClipClient {
    pub fn new(http: Client, username: &str) -> Self {
        Self {
            http,
            username: username.to_string(),
            relogin: Arc::default(),
        }
    }
}

/// Retrieves the HTTP client and aluno_ids for the given session.
/// Returns `Err` if the session is not found or has expired.
pub fn get_session(
    state: &State<'_, AppState>,
    session_id: &str,
) -> Result<(ClipClient, HashMap<String, String>), String> {
    let sessions = state.sessions.lock();
    match sessions.get(session_id) {
        Some(s) => Ok((s.client.clone(), s.aluno_ids.clone())),
        None => Err(SESSION_EXPIRED.to_string()),
    }
}

/// The session's client, if `student_id` is one of the session's own students. The cache
/// is shared by every login on this computer, so this keeps one account from reading pages
/// cached for another.
pub fn get_student_session(
    state: &State<'_, AppState>,
    session_id: &str,
    student_id: &str,
) -> Result<ClipClient, String> {
    let (client, aluno_ids) = get_session(state, session_id)?;
    check_student(&aluno_ids, student_id)?;
    Ok(client)
}

fn check_student(aluno_ids: &HashMap<String, String>, student_id: &str) -> Result<(), String> {
    if aluno_ids.values().any(|id| id == student_id) {
        Ok(())
    } else {
        Err(UNKNOWN_STUDENT.to_string())
    }
}

/// Sends a request to CLIP. When CLIP's session has expired it serves its login page instead,
/// so this logs the same client back in with the saved login and sends it again once.
pub async fn fetch(client: &ClipClient, request: &Request) -> Result<Vec<u8>, String> {
    match send(&client.http, request).await? {
        Some(bytes) => Ok(bytes),
        None => {
            let _relogin = client.relogin.lock().await;
            // Another request may have logged back in while this one waited
            if let Some(bytes) = send(&client.http, request).await? {
                return Ok(bytes);
            }
            let password =
                saved_password_for(&client.username, load_credentials()).ok_or(SESSION_EXPIRED)?;
            post_login(&client.http, &client.username, &password).await?;
            send(&client.http, request)
                .await?
                .ok_or_else(|| SESSION_EXPIRED.to_string())
        }
    }
}

/// The saved password, only if it belongs to `username`: the keyring may hold another
/// person's login, and re-logging this client with it would switch accounts.
fn saved_password_for(username: &str, saved: Option<(String, String)>) -> Option<String> {
    saved
        .filter(|(user, _)| user == username)
        .map(|(_, pass)| pass)
}

/// `None` when CLIP answered with its login page.
async fn send(client: &Client, request: &Request) -> Result<Option<Vec<u8>>, String> {
    let mut builder = client.request(request.method.clone(), &request.url);
    if let Some(body) = &request.body {
        builder = builder
            .header(CONTENT_TYPE, FORM_CONTENT_TYPE)
            .body(body.clone());
    }
    let response = builder.send().await.map_err(net_error)?;
    if !response.status().is_success() {
        return Err(http_error(request, response.status()));
    }
    if is_raides_redirect(response.url()) {
        return Err(RAIDES_REQUIRED.to_string());
    }
    let is_html = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    let bytes = response.bytes().await.map_err(net_error)?.to_vec();
    Ok((!(is_html && is_login_page(&bytes))).then_some(bytes))
}

pub fn is_login_page(html: &[u8]) -> bool {
    const MARKER: &[u8] = br#"id="loginForm""#;
    html.windows(MARKER.len()).any(|w| w == MARKER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::RequestKind;

    #[test]
    fn detects_clip_login_page() {
        assert!(is_login_page(
            br#"<form id="loginForm" action="/login-router" method="POST">"#
        ));
        assert!(!is_login_page(
            b"<html><a href=\"/utente/eu/aluno\">Aluno</a></html>"
        ));
    }

    #[test]
    fn only_the_sessions_own_students_are_allowed() {
        let ids = HashMap::from([("Ana Silva".to_string(), "123".to_string())]);
        assert_eq!(check_student(&ids, "123"), Ok(()));
        assert_eq!(check_student(&ids, "456"), Err(UNKNOWN_STUDENT.to_string()));
    }

    #[test]
    fn relogin_only_with_own_saved_password() {
        let saved = || Some(("a.user".to_string(), "pw".to_string()));
        assert_eq!(saved_password_for("a.user", saved()).as_deref(), Some("pw"));
        assert_eq!(saved_password_for("b.user", saved()), None);
        assert_eq!(saved_password_for("a.user", None), None);
    }

    #[tokio::test]
    async fn fetch_gives_up_on_a_server_that_stops_answering() {
        // Accepts the connection, then never sends a byte.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (_socket, _) = listener.accept().await.unwrap();
            std::future::pending::<()>().await;
        });
        let http = client_builder()
            .read_timeout(Duration::from_millis(200))
            .build()
            .unwrap();
        let client = ClipClient::new(http, "");
        let started = std::time::Instant::now();
        let err = fetch(&client, &Request::file(format!("http://{addr}/page")))
            .await
            .unwrap_err();
        assert_eq!(err, crate::errors::CLIP_TIMEOUT);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[tokio::test]
    async fn fetch_waiting_on_a_relogin_retries_before_logging_in_itself() {
        // The first answer is the login page; by the retry, another request has logged in.
        let served = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = served.clone();
        let mut server = mockito::Server::new_async().await;
        let _m = server
            .mock("GET", "/page")
            .with_header("content-type", "text/html")
            .with_body_from_request(move |_| {
                match counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                    0 => br#"<form id="loginForm">"#.to_vec(),
                    _ => b"<html>ok</html>".to_vec(),
                }
            })
            .expect(2)
            .create();
        // No saved login for this user: had it tried to log in, it would have failed.
        let client = ClipClient::new(Client::new(), "nobody-saved");
        let bytes = fetch(&client, &Request::file(format!("{}/page", server.url())))
            .await
            .unwrap();
        assert_eq!(bytes, b"<html>ok</html>");
    }

    #[tokio::test]
    async fn fetch_posts_the_body_as_a_form() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/page")
            .match_header("content-type", FORM_CONTENT_TYPE)
            .match_body("age=20")
            .with_header("content-type", "text/html")
            .with_body("<html>ok</html>")
            .create();
        let client = ClipClient::new(Client::new(), "");
        let request = Request::post(
            RequestKind::Tests,
            format!("{}/page", server.url()),
            b"age=20".to_vec(),
        );
        let bytes = fetch(&client, &request).await.unwrap();
        assert_eq!(bytes, b"<html>ok</html>");
        mock.assert();
    }

    #[tokio::test]
    async fn fetch_passes_through_normal_pages() {
        let mut server = mockito::Server::new_async().await;
        let _m = server
            .mock("GET", "/page")
            .with_header("content-type", "text/html")
            .with_body("<html>ok</html>")
            .create();
        let client = ClipClient::new(Client::new(), "");
        let bytes = fetch(&client, &Request::file(format!("{}/page", server.url())))
            .await
            .unwrap();
        assert_eq!(bytes, b"<html>ok</html>");
    }
}
