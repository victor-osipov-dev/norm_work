use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Frontend {
    #[env("FRONTEND_URL", default = "http://localhost:3000")]
    pub url: String,
}
