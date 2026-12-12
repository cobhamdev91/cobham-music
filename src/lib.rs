//! Shared core library for Cobham Music (reused by both Desktop and iOS targets).

pub mod api;
#[cfg(feature = "desktop")]
pub mod decode;
pub mod downloads;
pub mod eq;
pub mod error;
pub mod i18n;
pub mod innertube_stream;
pub mod lyrics;
pub mod queue;
pub mod session;
pub mod stream;
pub mod translate;
