mod config;
mod errors;
mod extraction;
mod handlers;
mod mapping;
mod merit;
mod types;

use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};
use secrecy::ExposeSecret;
use tokio::sync::RwLock;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::services::ServeDir;
use tracing::{error, info, warn};

use crate::config::AppConfig;
use crate::extraction::InvoiceExtractor;
use crate::merit::AccountingClient;
use crate::merit::types::TaxEntry;

pub enum TaxCacheStatus {
    Loading,
    Loaded(Vec<TaxEntry>),
    Failed(String),
}

#[derive(Clone)]
pub struct AppState {
    pub extractor: Arc<dyn InvoiceExtractor>,
    pub accounting: Arc<dyn AccountingClient>,
    pub tax_cache: Arc<RwLock<TaxCacheStatus>>,
}

#[tokio::main]
async fn main() {
    // 1. Load config
    let config = match AppConfig::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("FATAL: configuration error: {e}");
            std::process::exit(1);
        }
    };

    // 2. Initialize logging
    init_logging(&config.log_format);

    info!("starting julia-merit invoice importer");

    // 3. Construct Merit client (tax cache fetch happens after server binds)
    let merit_client: Arc<dyn AccountingClient> = Arc::new(merit::client::MeritHttpClient::new(
        config.merit.base_url,
        config.merit.api_id,
        config.merit.api_key,
    ));

    let tax_cache: Arc<RwLock<TaxCacheStatus>> = Arc::new(RwLock::new(TaxCacheStatus::Loading));

    // 4. Load extraction prompt
    let prompt = match std::fs::read_to_string(&config.prompt_file) {
        Ok(p) if !p.trim().is_empty() => {
            info!(
                file = %config.prompt_file,
                length = p.len(),
                "extraction prompt loaded"
            );
            p
        }
        Ok(_) => {
            error!(file = %config.prompt_file, "extraction prompt file is empty");
            std::process::exit(1);
        }
        Err(e) => {
            error!(
                file = %config.prompt_file,
                error = %e,
                "failed to load extraction prompt"
            );
            std::process::exit(1);
        }
    };

    // 5. Construct extraction provider based on config
    let extractor: Arc<dyn InvoiceExtractor> = match config.extraction.provider.as_str() {
        "gemini" => {
            if config.extraction.gemini_api_key.expose_secret().is_empty() {
                warn!("GEMINI_API_KEY is not set — AI extraction will not be available.");
            }
            info!(model = %config.extraction.gemini_model, "using Gemini extraction provider");
            Arc::new(extraction::gemini::GeminiExtractor::new(
                config.extraction.gemini_api_key,
                config.extraction.gemini_model,
                prompt,
            ))
        }
        _ => {
            if config.extraction.api_key.expose_secret().is_empty() {
                warn!("ANTHROPIC_API_KEY is not set — AI extraction will not be available.");
            }
            info!(model = %config.extraction.model, "using Anthropic extraction provider");
            Arc::new(extraction::anthropic::AnthropicExtractor::new(
                config.extraction.api_key,
                config.extraction.model,
                prompt,
            ))
        }
    };

    // 6. Assemble app state
    let state = AppState {
        extractor,
        accounting: merit_client.clone(),
        tax_cache: tax_cache.clone(),
    };

    // 8. Build router
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(
            config
                .server
                .cors_origin
                .parse()
                .expect("invalid CORS_ORIGIN header value"),
        ))
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
        ])
        .allow_headers([axum::http::header::CONTENT_TYPE]);

    let api_routes = Router::new()
        .route("/api/parse", post(handlers::parse_invoice))
        .route("/api/submit/sales", post(handlers::submit_sales))
        .route("/api/submit/purchase", post(handlers::submit_purchase))
        .route("/api/health", get(handlers::health))
        .route("/api/ready", get(handlers::ready))
        .route("/api/taxes", get(handlers::get_tax_rates))
        .with_state(state);

    let app = Router::new()
        .merge(api_routes)
        .fallback_service(ServeDir::new(&config.server.frontend_dir))
        .layer(cors);

    // 9. Start server — bind BEFORE talking to Merit so localhost:PORT is
    //    always reachable and errors surface in the UI instead of a browser
    //    "site can't be reached" screen.
    let addr = format!("{}:{}", config.server.host, config.server.port);
    info!(address = %addr, "server starting");

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| {
            error!(address = %addr, error = %e, "failed to bind");
            std::process::exit(1);
        });

    info!(address = %addr, "server listening");

    // 10. Fetch Merit tax cache in the background. Server is already serving.
    {
        let merit = merit_client.clone();
        let cache = tax_cache.clone();
        tokio::spawn(async move {
            info!("fetching tax rates from Merit...");
            match merit.get_taxes().await {
                Ok(taxes) if !taxes.is_empty() => {
                    info!(count = taxes.len(), "tax rates loaded from Merit");
                    for tax in &taxes {
                        info!(
                            id = %tax.id,
                            code = %tax.code,
                            name = %tax.name,
                            pct = %tax.tax_pct,
                            "  tax rate"
                        );
                    }
                    *cache.write().await = TaxCacheStatus::Loaded(taxes);
                }
                Ok(_) => {
                    let msg = "Merit returned zero tax rates".to_string();
                    error!("{msg}");
                    *cache.write().await = TaxCacheStatus::Failed(msg);
                }
                Err(e) => {
                    let msg = format!("{e}");
                    error!(error = %msg, "failed to fetch tax rates from Merit");
                    *cache.write().await = TaxCacheStatus::Failed(msg);
                }
            }
        });
    }

    axum::serve(listener, app)
        .await
        .unwrap_or_else(|e| {
            error!(error = %e, "server error");
            std::process::exit(1);
        });
}

fn init_logging(format: &str) {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    if format == "json" {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .init();
    }
}
