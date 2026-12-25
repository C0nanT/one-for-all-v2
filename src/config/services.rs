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
