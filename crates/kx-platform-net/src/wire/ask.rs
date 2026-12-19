//! A request's head: one block in a wiped buffer sized once, as a header's value may be a key.

use crate::target::PORT;
use crate::{AGENT, Call, NetError, Verb};
use zeroize::Zeroizing;

/// After the path, the version every request speaks.
const VERSION: &str = " HTTP/1.1";
/// The headers every request sends.
const HOST: &str = "Host";
const USER_AGENT: &str = "User-Agent";
/// One request per connection, so an answer ends with it.
const CONNECTION: (&str, &str) = ("Connection", "close");
/// A body's length.
const LENGTH: &str = "Content-Length";
/// Between the verb and the path.
const SPACE: &str = " ";
/// Between a host and a port other than HTTPS's own.
const COLON: char = ':';
/// Between a header's name and its value.
const IS: &str = ": ";
/// Ends each line, and once more the head.
const CRLF: &str = "\r\n";

/// `call`'s head, wiped when dropped and sized before it is filled, so no growth leaves a copy of a key;
/// `Call::check` made each field one line.
///
/// # Errors
/// `Internal` when the room cannot be had.
pub(crate) fn head(call: &Call<'_>) -> Result<Zeroizing<Vec<u8>>, NetError> {
    let target = call.target;
    let mut host = target.host().to_owned();
    if target.port() != PORT {
        host.push(COLON);
        host.push_str(&target.port().to_string());
    }
    let length = (call.verb == Verb::Post).then(|| call.body.len().to_string());
    let own = [(HOST, host.as_str()), (USER_AGENT, AGENT), CONNECTION];
    let own = own
        .into_iter()
        .chain(length.as_deref().map(|n| (LENGTH, n)))
        .map(|(name, value)| (name, value.as_bytes()));
    let fields = own.chain(call.fields.iter().map(|f| (f.name, f.value)));
    let first = [call.verb.word(), SPACE, target.path(), VERSION, CRLF];
    let mut parts: Vec<&[u8]> = first.into_iter().map(str::as_bytes).collect();
    for (name, value) in fields {
        parts.extend([name.as_bytes(), IS.as_bytes(), value, CRLF.as_bytes()]);
    }
    parts.push(CRLF.as_bytes());
    let mut head = Zeroizing::new(Vec::new());
    head.try_reserve_exact(parts.iter().map(|p| p.len()).sum())
        .map_err(|_| NetError::Internal)?;
    for part in parts {
        head.extend_from_slice(part);
    }
    Ok(head)
}
