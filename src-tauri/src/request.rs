use std::fmt::Display;

use reqwest::Method;

use crate::constants::{
    CLIP_HOME, CLIP_SCHEDULE, CLIP_TESTS, PERIOD_N, PERIOD_TYPE, STUDENT, TYPE_FILE, UNIDADE, YEAR,
};
use crate::errors::INVALID_PERIOD;

/// What a request fetches. It decides how long the response is cached and how it is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    StudentInfo,
    Schedule,
    Tests,
    Documents,
    Photo,
}

/// A request to CLIP. Which arguments go in the URL and which in the body is decided by the
/// constructors, so callers only say what they want. CLIP answers some read-only queries to
/// POSTs, so a request is identified by its method, URL and body together.
#[derive(Debug, Clone)]
pub struct Request {
    pub kind: RequestKind,
    pub method: Method,
    pub url: String,
    pub body: Option<Vec<u8>>,
}

impl Request {
    pub fn get(kind: RequestKind, url: String) -> Self {
        Self {
            kind,
            method: Method::GET,
            url,
            body: None,
        }
    }

    /// A POST with a form-urlencoded `body`, which is what CLIP's forms send.
    // No CLIP page that needs one is read yet.
    #[allow(dead_code)]
    pub fn post(kind: RequestKind, url: String, body: Vec<u8>) -> Self {
        Self {
            kind,
            method: Method::POST,
            url,
            body: Some(body),
        }
    }

    /// The body as bytes: empty when there is none.
    pub fn body_bytes(&self) -> &[u8] {
        self.body.as_deref().unwrap_or_default()
    }

    pub fn photo(url: String) -> Self {
        Self::get(RequestKind::Photo, url)
    }

    /// A file of CLIP's, given its full URL.
    pub fn file(url: String) -> Self {
        Self::get(RequestKind::Documents, url)
    }

    pub fn student(student: &str) -> Self {
        Self::get(
            RequestKind::StudentInfo,
            format!("{}/aluno?aluno={}", CLIP_HOME, student),
        )
    }

    pub fn student_years(student: &str) -> Self {
        Self::get(
            RequestKind::StudentInfo,
            format!(
                "{}/aluno/ano_lectivo?aluno={}&instituição=97747",
                CLIP_HOME, student
            ),
        )
    }

    pub fn year_student(year: &str, student: &str) -> Self {
        Self::get(
            RequestKind::StudentInfo,
            format!(
                "{}/aluno/ano_lectivo?aluno={}&ano_lectivo={}",
                CLIP_HOME, student, year
            ),
        )
    }

    // Ex.: https://clip.fct.unl.pt/utente/eu/aluno/ano_lectivo/hor%E1rio?ano_lectivo=2026&institui%E7%E3o=97747&aluno=132271&tipo_de_per%EDodo_lectivo=s&per%EDodo_lectivo=2
    pub fn schedule(student: &str, year: &str, period: &str) -> Result<Self, String> {
        Ok(Self::get(
            RequestKind::Schedule,
            format!("{}?{}", CLIP_SCHEDULE, period_query(student, year, period)?),
        ))
    }

    // Ex.: https://clip.fct.unl.pt/utente/eu/aluno/acto_curricular/inscri%E7%E3o/testes_de_avalia%E7%E3o?aluno=131358&institui%E7%E3o=97747&ano_lectivo=2027&tipo_de_per%EDodo_lectivo=s&per%EDodo_lectivo=1
    pub fn tests(student: &str, year: &str, period: &str) -> Result<Self, String> {
        Ok(Self::get(
            RequestKind::Tests,
            format!("{}?{}", CLIP_TESTS, period_query(student, year, period)?),
        ))
    }

    pub fn documents(
        student: &str,
        year: &str,
        period: &str,
        type_period: &str,
        unit_id: &str,
        doc_type: &str,
    ) -> Self {
        Self::get(
            RequestKind::Documents,
            format!(
                "{}/aluno/ano_lectivo/unidades/unidade_curricular/actividade/documentos?{}={}&{}={}&{}={}&{}={}&{}={}&{}={}",
                CLIP_HOME, PERIOD_N, period, PERIOD_TYPE, type_period, YEAR, year, STUDENT, student, UNIDADE, unit_id, TYPE_FILE, doc_type
            ),
        )
    }
}

/// Query for a student's period page. `year` is CLIP's lective year ("2026" for 2025/26)
/// and `period` a ChairsByPeriod key ("s1", "s2", "t1", "t2"). Which period is current is
/// the frontend's call (lib/academic.ts), so the calendar lives in one place.
fn period_query(student: &str, year: &str, period: &str) -> Result<String, String> {
    let valid_year = year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit());
    if !valid_year || !matches!(period, "s1" | "s2" | "t1" | "t2") {
        return Err(INVALID_PERIOD.to_string());
    }
    let (period_type, period_n) = period.split_at(1);
    // TODO: institui%E7%E3o (97747 = FCT) is hardcoded for now; extract it dynamically from CLIP HTML.
    Ok(format!(
        "ano_lectivo={}&institui%E7%E3o=97747&{}={}&{}={}&{}={}",
        year, STUDENT, student, PERIOD_TYPE, period_type, PERIOD_N, period_n
    ))
}

/// Method and URL only: the body may hold what the user typed, so it stays out of logs.
impl Display for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.method, self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_period_pages_for_the_given_year_and_period() {
        let request = Request::schedule("123", "2026", "s2").unwrap();
        assert_eq!(request.method, Method::GET);
        assert_eq!(request.body, None);
        assert!(request.url.ends_with(
            "?ano_lectivo=2026&institui%E7%E3o=97747&aluno=123&tipo_de_per%EDodo_lectivo=s&per%EDodo_lectivo=2"
        ));
        let request = Request::tests("123", "2027", "t1").unwrap();
        assert!(request
            .url
            .contains("&tipo_de_per%EDodo_lectivo=t&per%EDodo_lectivo=1"));
    }

    #[test]
    fn rejects_unknown_years_and_periods() {
        for (year, period) in [
            ("2026", "s3"),
            ("2026", ""),
            ("26", "s1"),
            ("2026&x=1", "s1"),
        ] {
            assert_eq!(
                Request::schedule("123", year, period).unwrap_err(),
                INVALID_PERIOD,
                "{year} {period}"
            );
        }
    }

    #[test]
    fn a_post_carries_its_body_and_a_get_has_none() {
        let post = Request::post(
            RequestKind::Tests,
            "http://x/a?y=1".into(),
            b"age=20".to_vec(),
        );
        assert_eq!(post.method, Method::POST);
        assert_eq!(post.body_bytes(), b"age=20");

        let get = Request::file("http://x/a".into());
        assert_eq!(get.method, Method::GET);
        assert!(get.body_bytes().is_empty());
    }

    #[test]
    fn display_shows_method_and_url_but_not_the_body() {
        let post = Request::post(
            RequestKind::Tests,
            "http://x/a".into(),
            b"secret=1".to_vec(),
        );
        assert_eq!(post.to_string(), "POST http://x/a");
    }
}
