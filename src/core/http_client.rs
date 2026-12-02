// HTTP Client wrapper around `reqwest` with error handling and JSON support.
// /src/core/http_client.rs

use reqwest::{Client, Method, RequestBuilder, Response, StatusCode, header::HeaderMap};
use serde::{Serialize, de::DeserializeOwned};
use std::time::Duration;
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct HttpClient {
    inner: Client,
}

#[derive(Debug, Error)]
pub enum HttpClientError {
    #[error("invalid HTTP method '{0}'")]
    InvalidMethod(String),

    #[error("failed to serialize request body: {0}")]
    Serialize(#[from] serde_json::Error),

    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("unexpected HTTP status {status}: {body}")]
    UnexpectedStatus { status: StatusCode, body: String },
}

impl HttpClient {
    pub fn new(timeout_secs: u64, user_agent: impl Into<String>) -> Result<Self, HttpClientError> {
        let inner = Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .connect_timeout(Duration::from_secs(5))
            .user_agent(user_agent.into())
            .build()?;

        Ok(Self { inner })
    }

    pub fn request(&self, method: Method, url: &str) -> RequestBuilder {
        self.inner.request(method, url)
    }

    pub fn get(&self, url: &str) -> RequestBuilder {
        self.inner.get(url)
    }

    pub fn post(&self, url: &str) -> RequestBuilder {
        self.inner.post(url)
    }

    pub fn put(&self, url: &str) -> RequestBuilder {
        self.inner.put(url)
    }

    pub fn patch(&self, url: &str) -> RequestBuilder {
        self.inner.patch(url)
    }

    pub fn delete(&self, url: &str) -> RequestBuilder {
        self.inner.delete(url)
    }

    /// Sends a request with optional query pairs, headers, and an optional JSON body,
    /// returning the raw `Response` after checking for 2xx status.
    pub async fn send_checked<Q, B>(
        &self,
        method: Method,
        url: &str,
        query: Option<&Q>,
        headers: Option<&HeaderMap>,
        json_body: Option<&B>,
    ) -> Result<Response, HttpClientError>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
    {
        let mut req = self.inner.request(method, url);

        if let Some(q) = query {
            req = req.query(q);
        }

        if let Some(h) = headers {
            req = req.headers(h.clone());
        }

        if let Some(body) = json_body {
            req = req.json(body);
        }

        let resp = req.send().await?;
        let status = resp.status();

        if !status.is_success() {
            let body_text = resp
                .text()
                .await
                .unwrap_or_else(|_| "<unreadable response body>".to_string());
            return Err(HttpClientError::UnexpectedStatus {
                status,
                body: body_text,
            });
        }

        Ok(resp)
    }

    /// Sends a request and deserializes a 2xx JSON response into `T`.
    pub async fn get_json<T, Q>(
        &self,
        url: &str,
        query: Option<&Q>,
        headers: Option<&HeaderMap>,
    ) -> Result<T, HttpClientError>
    where
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
    {
        let resp = self
            .send_checked::<Q, ()>(Method::GET, url, query, headers, None)
            .await?;
        let parsed = resp.json::<T>().await?;
        Ok(parsed)
    }

    /// Sends a JSON payload (`POST` by default or any `Method`) and deserializes a 2xx JSON response into `T`.
    pub async fn send_json<T, Q, B>(
        &self,
        method: Method,
        url: &str,
        query: Option<&Q>,
        headers: Option<&HeaderMap>,
        body: &B,
    ) -> Result<T, HttpClientError>
    where
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
    {
        let resp = self
            .send_checked(method, url, query, headers, Some(body))
            .await?;
        let parsed = resp.json::<T>().await?;
        Ok(parsed)
    }
}
