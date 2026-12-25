use laravel::config::Section;
use laravel::time::ExactDuration;

#[derive(Clone, Section)]
pub struct TacomConfig {
    #[env("TACOM_BASE_URL", default = "https://api.tacom.srv.br")]
    pub base_url: String,

    /// How long to wait for each call.
    #[env("TACOM_TIMEOUT", seconds, default = 15)]
    pub timeout: ExactDuration,
}

/// Only set while the v1 data is being imported.
#[derive(Clone, Section)]
pub struct V1Config {
    /// It stays out of `APP_PREVIOUS_KEYS`, which would make it valid for cookies and sessions too.
    #[env("APP_KEY_V1")]
    pub key: Option<String>,
}
