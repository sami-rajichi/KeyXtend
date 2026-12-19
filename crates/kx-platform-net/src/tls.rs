//! The HTTPS adapter for Linux and macOS (ADR-0102): one connection per request, TLS 1.2 or 1.3 by rustls, each
//! server's certificate checked against the system's trusted list, redirects handed back unfollowed, and no cookies,
//! sign-in or proxy.

#[cfg(test)]
mod tests;

use crate::range::{RANGE, range_value};
use crate::wire::{Line, dial, exchange, fault, wait};
use crate::{Call, Field, Hop, Http, NetError, Reply, Verb};
use rustls::client::Resumption;
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::ServerName;
use rustls::version::{TLS12, TLS13};
use rustls::{ClientConfig, ClientConnection, StreamOwned};
use rustls_platform_verifier::BuilderVerifierExt;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

/// The one protocol asked of a server.
const HTTP11: &[u8] = b"http/1.1";
/// A download's stop flag: it ends between two reads of its body instead.
static NEVER: AtomicBool = AtomicBool::new(false);

/// Sends GET and POST requests over TLS, straight to the server.
#[derive(Debug, Default)]
pub struct TlsHttp {
    /// The TLS rules, made at the first request, as they read the system's trusted certificates.
    rules: OnceLock<Arc<ClientConfig>>,
}

impl TlsHttp {
    /// A client that trusts what the system trusts.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The TLS rules, made once.
    ///
    /// # Errors
    /// `Internal` when the system's trusted certificates cannot be read.
    fn rules(&self) -> Result<Arc<ClientConfig>, NetError> {
        if let Some(rules) = self.rules.get() {
            return Ok(Arc::clone(rules));
        }
        let rules = Arc::new(trusted()?);
        Ok(Arc::clone(self.rules.get_or_init(|| rules)))
    }

    /// Sends `call`, whose head is checked, once the server has proved its name.
    fn ask(&self, call: &Call<'_>) -> Result<Reply, NetError> {
        let wait = wait(call.stall_s);
        let (host, port) = (call.target.host(), call.target.port());
        let name = ServerName::try_from(host.to_owned()).map_err(|_| NetError::NotHttps)?;
        let tls = ClientConnection::new(self.rules()?, name).map_err(|_| NetError::Internal)?;
        call.stopped()?;
        let line = Line::new(dial(host, port, wait)?, Instant::now() + wait);
        let mut stream = StreamOwned::new(tls, line);
        // The whole handshake first, so nothing of the request is written for a server that is not the one named.
        let StreamOwned { conn, sock } = &mut stream;
        conn.complete_io(sock).map_err(|e| fault(&e))?;
        if conn.is_handshaking() {
            return Err(NetError::Net);
        }
        sock.lift();
        exchange(stream, call)
    }
}

impl Http for TlsHttp {
    fn send(&self, hop: &Hop<'_>) -> Result<Reply, NetError> {
        let range = range_value(hop.from);
        let field = range.as_ref().map(|value| Field {
            name: RANGE,
            value: value.as_bytes(),
        });
        self.ask(&Call {
            target: hop.target,
            verb: Verb::Get,
            fields: field.as_slice(),
            body: &[],
            keep: &[],
            stall_s: hop.stall_s,
            stop: &NEVER,
        })
    }

    fn deliver(&self, call: &Call<'_>) -> Result<Reply, NetError> {
        call.check()?;
        self.ask(call)
    }
}

/// TLS 1.2 and 1.3 with the system's trusted certificates, HTTP/1.1 alone, no certificate of ours and nothing kept
/// between connections.
fn trusted() -> Result<ClientConfig, NetError> {
    let rules = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_protocol_versions(&[&TLS13, &TLS12])
        .and_then(BuilderVerifierExt::with_platform_verifier)
        .map_err(|_| NetError::Internal)?;
    Ok(plain(rules.with_no_client_auth()))
}

/// `rules` that ask for HTTP/1.1 alone and keep nothing that would let a server know us again.
fn plain(mut rules: ClientConfig) -> ClientConfig {
    rules.alpn_protocols = vec![HTTP11.to_vec()];
    rules.resumption = Resumption::disabled();
    rules
}
