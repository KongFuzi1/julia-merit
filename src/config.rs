use secrecy::SecretString;

pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub frontend_dir: String,
    pub cors_origin: String,
}

pub struct MeritConfig {
    pub base_url: String,
    pub api_id: SecretString,
    pub api_key: SecretString,
}

pub struct ExtractionConfig {
    pub api_key: SecretString,
    pub model: String,
    pub provider: String,
    pub gemini_api_key: SecretString,
    pub gemini_model: String,
}

pub struct AppConfig {
    pub server: ServerConfig,
    pub merit: MeritConfig,
    pub extraction: ExtractionConfig,
    pub prompt_file: String,
    pub log_format: String,
}

impl AppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();

        let merit_api_id = env_required("MERIT_API_ID")?;
        let merit_api_key = env_required("MERIT_API_KEY")?;

        let anthropic_api_key = env_optional("ANTHROPIC_API_KEY").unwrap_or_default();
        let gemini_api_key = env_optional("GEMINI_API_KEY").unwrap_or_default();

        // Auto-detect provider: if GEMINI_API_KEY is set, use gemini; otherwise anthropic
        let provider = env_optional("EXTRACTION_PROVIDER").unwrap_or_else(|| {
            if !gemini_api_key.is_empty() {
                "gemini".into()
            } else {
                "anthropic".into()
            }
        });

        Ok(AppConfig {
            server: ServerConfig {
                host: env_optional("HOST").unwrap_or_else(|| "0.0.0.0".into()),
                port: env_optional("PORT")
                    .unwrap_or_else(|| "3000".into())
                    .parse()
                    .map_err(|_| ConfigError::InvalidValue("PORT".into()))?,
                frontend_dir: env_optional("FRONTEND_DIR").unwrap_or_else(|| "./frontend/".into()),
                cors_origin: env_optional("CORS_ORIGIN")
                    .unwrap_or_else(|| "http://localhost:3000".into()),
            },
            merit: MeritConfig {
                base_url: env_optional("MERIT_BASE_URL")
                    .unwrap_or_else(|| "https://aktiva.merit.ee/api/v1".into()),
                api_id: SecretString::from(merit_api_id),
                api_key: SecretString::from(merit_api_key),
            },
            extraction: ExtractionConfig {
                api_key: SecretString::from(anthropic_api_key),
                model: env_optional("ANTHROPIC_MODEL")
                    .unwrap_or_else(|| "claude-haiku-4-5-20251001".into()),
                provider,
                gemini_api_key: SecretString::from(gemini_api_key),
                gemini_model: env_optional("GEMINI_MODEL")
                    .unwrap_or_else(|| "gemini-3.1-flash-lite".into()),
            },
            prompt_file: env_optional("PROMPT_FILE")
                .unwrap_or_else(|| "./prompts/invoice_extraction.txt".into()),
            log_format: env_optional("LOG_FORMAT").unwrap_or_default(),
        })
    }
}

fn env_required(key: &str) -> Result<String, ConfigError> {
    std::env::var(key).map_err(|_| ConfigError::Missing(key.into()))
}

fn env_optional(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.is_empty())
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    Missing(String),
    #[error("invalid value for environment variable: {0}")]
    InvalidValue(String),
}
