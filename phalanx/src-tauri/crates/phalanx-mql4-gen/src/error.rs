//! Error types for the MQL4 EA generator.

/// All errors the generator can produce. Pure — no I/O error variants here;
/// those belong to the host's service layer.
#[derive(Debug, thiserror::Error)]
pub enum GeneratorError {
    /// A Tera template failed to parse or render.
    #[error("template load error: {0}")]
    TemplateLoad(#[from] tera::Error),

    /// The requested template name does not exist in the Tera instance.
    #[error("template not found: {template}")]
    TemplateNotFound { template: String },

    /// Context serialisation into Tera::Context failed.
    #[error("context serialisation failed: {0}")]
    Context(#[from] serde_json::Error),

    /// Render-time error not covered by TemplateLoad (e.g., missing variable).
    #[error("render error: {0}")]
    Render(String),
}
