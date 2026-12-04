// Errors for the user, as codes the frontend translates (lib/i18n.ts, "error.<code>").
// A code may carry one value after a "|": "clip_http_error|503". Details for debugging go
// to the log instead.

pub const SESSION_EXPIRED: &str = "session_expired";
pub const CLIP_TIMEOUT: &str = "clip_timeout";
pub const CLIP_UNREACHABLE: &str = "clip_unreachable";
pub const INVALID_CREDENTIALS: &str = "invalid_credentials";
pub const LOGIN_FAILED: &str = "login_failed";
pub const CACHE_ERROR: &str = "cache_error";
pub const STUDENT_INFO_UNREADABLE: &str = "student_info_unreadable";
pub const SCHEDULE_UNREADABLE: &str = "schedule_unreadable";
pub const INVALID_FILE_LINK: &str = "invalid_file_link";
pub const UNKNOWN_STUDENT: &str = "unknown_student";
pub const DOWNLOAD_CANCELLED: &str = "download_cancelled";
pub const SETTINGS_SAVE_FAILED: &str = "settings_save_failed";
pub const SAVE_FAILED: &str = "save_failed";
pub const ZIP_EMPTY: &str = "zip_empty";
pub const INVALID_PERIOD: &str = "invalid_period";
pub const NO_STUDENT_DATA: &str = "no_student_data";
/// CLIP sends the student to its RAIDES form until they fill it in, and shows no other page.
pub const RAIDES_REQUIRED: &str = "raides_required";
pub const OPEN_CLIP_FAILED: &str = "open_clip_failed";

/// The path CLIP redirects to while the RAIDES form is not filled in.
pub const RAIDES_PATH: &str = "/ficha_raides";

/// True when CLIP answered with its RAIDES form instead of the page asked for.
pub fn is_raides_redirect(url: &reqwest::Url) -> bool {
    url.path().starts_with(RAIDES_PATH)
}

/// A failed request to CLIP, as an error for the user.
pub fn net_error(e: reqwest::Error) -> String {
    log::warn!("CLIP request failed: {e}");
    if e.is_timeout() {
        CLIP_TIMEOUT
    } else {
        CLIP_UNREACHABLE
    }
    .to_string()
}

/// CLIP answered `request` with an error status.
pub fn http_error(request: impl std::fmt::Display, status: reqwest::StatusCode) -> String {
    log::warn!("CLIP answered {request} with {status}");
    format!("clip_http_error|{}", status.as_u16())
}

/// A unit with no files to download.
pub fn no_files(unit: &str) -> String {
    format!("no_files|{unit}")
}
