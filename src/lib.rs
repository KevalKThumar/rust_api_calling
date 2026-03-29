#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// Core HTTP client, builder, session store, and HTTP method types.
pub mod client;
/// Strongly-typed error types for all API call failures.
pub mod error;
/// Per-request configuration (timeout, headers, bearer token).
pub mod request;
/// Generic API response wrapper with status, headers, and typed body.
pub mod response;

// Re-export the public API at the crate root for ergonomic usage:
//   use rust_api_calling::{ApiClient, ApiError, RequestConfig, ApiResponse};
pub use client::{ApiClient, ApiClientBuilder, HttpMethod, SessionStore};
pub use error::ApiError;
pub use request::RequestConfig;
pub use response::ApiResponse;
