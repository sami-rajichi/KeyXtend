//! The HTTPS client the network jobs ask with: `WinHTTP` on Windows, and rustls on Linux and macOS (ADR-0102).

use kx_platform_net::Http;

/// The client the shipped jobs ask with.
#[cfg(windows)]
pub fn live() -> Box<dyn Http> {
    Box::new(kx_platform_net::WinHttp::new())
}

/// The client the shipped jobs ask with.
#[cfg(unix)]
pub fn live() -> Box<dyn Http> {
    Box::new(kx_platform_net::TlsHttp::new())
}
