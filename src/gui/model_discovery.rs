//! Listing a channel's models is read-only. Retries here never replay an inference.
use std::time::{Duration, Instant};

use reqwest::{blocking::Client, header::RETRY_AFTER};
use url::Url;

use super::{
    AppConfig, ModelListCandidate, apply_outbound_blocking_proxy, extract_model_ids,
    model_list_candidates, provider_base_url_with_v1, provider_display_base_url,
};

const RETRY_DELAY: Duration = Duration::from_millis(250);

#[cfg(test)]
mod tests;

pub(super) fn fetch_remote_models(
    config: Option<&AppConfig>,
    base_url: &str,
    models_url: Option<&str>,
    fallback_models_urls: &[String],
    api_key: &str,
    timeout_secs: u64,
) -> Result<(Vec<String>, String), String> {
    let timeout = Duration::from_secs(timeout_secs.max(1));
    let builder = Client::builder()
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(10).min(timeout))
        .timeout(timeout);
    let client = match config {
        Some(config) => crate::outbound_http::apply_blocking_proxy(
            builder,
            &config.outbound_proxy,
            config.local_listen_port(),
        )
        .map_err(|err| err.to_string()),
        None => apply_outbound_blocking_proxy(builder),
    }
    .map_err(|_| "Unable to load outbound proxy configuration".to_owned())?
    .build()
    .map_err(|err| transport_failure(err).message)?;

    discover(
        &client,
        base_url,
        model_list_candidates(base_url, models_url, fallback_models_urls),
        api_key.trim(),
        timeout,
    )
}

struct Failure {
    message: String,
    retry_after: Option<Duration>,
}

impl Failure {
    fn permanent(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry_after: None,
        }
    }
}

fn transport_failure(error: reqwest::Error) -> Failure {
    // Classify the underlying chain, but never copy a proxy's text, a redirect
    // target or any raw credentials into the dialog or the diagnostic log.
    let error = error.without_url();
    let detail = super::update::update_error_details(&error).to_ascii_lowercase();
    let retry = !error.is_builder()
        && !error.is_redirect()
        && (error.is_connect()
            || error.is_timeout()
            || error.is_request()
            || error.is_body()
            || error.is_decode());
    let cause = if error.is_timeout() {
        "request timed out"
    } else if detail.contains("dns") || detail.contains("lookup address") {
        "DNS lookup failed"
    } else if detail.contains("proxy") || detail.contains("tunnel") {
        "proxy connection failed"
    } else if detail.contains("certificate") || detail.contains("tls") {
        "TLS handshake or certificate validation failed"
    } else if error.is_body() || error.is_decode() {
        "response interrupted or could not be decoded"
    } else if error.is_connect() {
        "connection failed"
    } else if error.is_redirect() {
        "redirect failed"
    } else if error.is_builder() {
        "invalid request configuration"
    } else {
        "request interrupted"
    };
    let mut source = std::error::Error::source(&error);
    let mut message = cause.to_owned();
    while let Some(err) = source {
        if let Some(code) = err
            .downcast_ref::<std::io::Error>()
            .and_then(|e| e.raw_os_error())
        {
            message.push_str(&format!(" (OS {code})"));
            break;
        }
        source = err.source();
    }
    Failure {
        message,
        retry_after: retry.then_some(RETRY_DELAY),
    }
}

fn request_models(
    client: &Client,
    url: &str,
    api_key: &str,
    remaining: Duration,
) -> Result<(Vec<String>, bool), Failure> {
    let mut request = client.get(url).timeout(remaining);
    if !api_key.is_empty() {
        request = request.bearer_auth(api_key);
    }
    let response = request.send().map_err(transport_failure)?;
    let status = response.status();
    if !status.is_success() {
        // An error body can echo an API key. Do not read it or let a broken
        // body turn a non-retryable authentication error into a retry.
        let retry_after = match status.as_u16() {
            408 | 429 | 500 | 502 | 503 | 504 => match response.headers().get(RETRY_AFTER) {
                Some(value) => value
                    .to_str()
                    .ok()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .map(Duration::from_secs),
                None => Some(RETRY_DELAY),
            },
            _ => None,
        };
        return Err(Failure {
            message: format!("HTTP {status}"),
            retry_after,
        });
    }
    let redirected = response.url().as_str() != url;
    let body = response.bytes().map_err(transport_failure)?;
    let json = serde_json::from_slice(&body)
        .map_err(|_| Failure::permanent("response is not valid JSON"))?;
    let models = extract_model_ids(&json);
    if models.is_empty() {
        return Err(Failure::permanent("response contains no models"));
    }
    Ok((models, redirected))
}

fn discover(
    client: &Client,
    base_url: &str,
    candidates: Vec<ModelListCandidate>,
    api_key: &str,
    timeout: Duration,
) -> Result<(Vec<String>, String), String> {
    let started = Instant::now();
    let mut first_error = None;
    'candidates: for (index, candidate) in candidates.into_iter().enumerate() {
        let url = Url::parse(&candidate.url).map_err(|_| "Invalid model-list URL")?;
        // Report the origin and candidate number, never an arbitrary path or query.
        let mut label = url.origin().ascii_serialization();
        if url.path() == "/models" || url.path() == "/v1/models" {
            label.push_str(url.path());
        }
        if !api_key.is_empty() {
            label = label.replace(api_key, "<redacted>");
        }
        for attempt in 1..=2 {
            let remaining = timeout.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                break 'candidates;
            }
            let failure = match request_models(client, &candidate.url, api_key, remaining) {
                Ok((models, redirected)) => {
                    // A redirect is not evidence that we should persist a new base URL.
                    let normalized = if redirected
                        && provider_base_url_with_v1(base_url).as_deref()
                            == Some(candidate.normalized_base_url.as_str())
                    {
                        provider_display_base_url(base_url)
                    } else {
                        candidate.normalized_base_url
                    };
                    return Ok((models, normalized));
                }
                Err(failure) => failure,
            };
            tracing::warn!(
                target: "codexhub::network",
                endpoint = %label, candidate = index + 1, attempt,
                elapsed_ms = started.elapsed().as_millis() as u64,
                reason = %failure.message, "model list request failed"
            );
            first_error.get_or_insert_with(|| format!("{label}: {}", failure.message));
            let Some(delay) = failure.retry_after.filter(|_| attempt == 1) else {
                break;
            };
            if delay >= timeout.saturating_sub(started.elapsed()) {
                break;
            }
            std::thread::sleep(delay);
        }
    }
    Err(first_error.unwrap_or_else(|| "Invalid model-list URL".to_owned()))
}
