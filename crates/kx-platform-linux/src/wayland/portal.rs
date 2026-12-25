//! The `RemoteDesktop` portal's session (P15, ADR-0075, ADR-0083): the keyboard and the pointer asked with the last
//! restore token and `persist_mode` 2, so the system's dialog shows only the first time, then `ConnectToEIS` hands over
//! the socket. Each call waits the table's time at most; the user's answer to the dialog has no limit.

use super::wait::within;
use super::{Fault, Portal};
use crate::bus::name;
use ashpd::desktop::remote_desktop::{
    ConnectToEISOptions, DeviceType, RemoteDesktop, SelectDevicesOptions, StartOptions,
};
use ashpd::desktop::{CreateSessionOptions, PersistMode, Session};
use ashpd::{Error, PortalError};
use kx_module_api::Redacted;
use std::os::fd::OwnedFd;
use zbus::connection::{Builder, Connection};

/// What the portal granted: the bus and the session, which must live while typing does, the EIS socket and the token
/// for the next start.
pub(super) struct Granted {
    pub bus: Connection,
    pub session: Session<RemoteDesktop>,
    pub socket: OwnedFd,
    pub token: Option<Redacted<String>>,
}

/// Asks for the keyboard and the pointer with the last `token`, kept until the user revokes it (`ExplicitlyRevoked`).
///
/// # Errors
/// The `Fault` that leaves typing off: no portal, an old one, a late step, a refusal, or another failure.
pub(super) async fn ask(t: &Portal, token: Option<&Redacted<String>>) -> Result<Granted, Fault> {
    let bus = Builder::session()
        .method_timeout(t.wait())
        .build()
        .await
        .map_err(|_| Fault::NoPortal)?;
    name::tell(&bus).await;
    let remote = RemoteDesktop::with_connection(bus.clone())
        .await
        .map_err(|e| fault(&e))?;
    if remote.version() < t.version {
        return Err(Fault::Old);
    }
    let session = devices(&remote, t, token).await?;
    // The user's answer to the system's dialog takes as long as it takes.
    let start = remote.start(&session, None, StartOptions::default()).await;
    let started = start.and_then(|r| r.response()).map_err(|e| fault(&e))?;
    let token = started.restore_token().map(|w| Redacted::new(w.to_owned()));
    let socket = remote
        .connect_to_eis(&session, ConnectToEISOptions::default())
        .await
        .map_err(|e| fault(&e))?;
    Ok(Granted {
        bus,
        session,
        socket,
        token,
    })
}

/// A session for the keyboard and the pointer with `token`; each step answers at once, so `Late` when one takes longer
/// than the table's wait.
async fn devices(
    remote: &RemoteDesktop,
    t: &Portal,
    token: Option<&Redacted<String>>,
) -> Result<Session<RemoteDesktop>, Fault> {
    let made = within(
        t.wait(),
        remote.create_session(CreateSessionOptions::default()),
    )
    .await;
    let session = made.ok_or(Fault::Late)?.map_err(|e| fault(&e))?;
    let wanted = SelectDevicesOptions::default()
        .set_devices(DeviceType::KEYBOARD | DeviceType::POINTER)
        .set_persist_mode(PersistMode::ExplicitlyRevoked)
        .set_restore_token(token.map(|w| w.expose().as_str()));
    let chosen = within(t.wait(), remote.select_devices(&session, wanted)).await;
    let chosen = chosen.ok_or(Fault::Late)?;
    chosen.and_then(|r| r.response()).map_err(|e| fault(&e))?;
    Ok(session)
}

/// The fault an ashpd error reads as; a dismissed or denied dialog is a refusal.
fn fault(e: &Error) -> Fault {
    match e {
        Error::Response(_)
        | Error::Portal(PortalError::Cancelled(_) | PortalError::NotAllowed(_)) => Fault::Refused,
        Error::PortalNotFound(_) => Fault::NoPortal,
        Error::RequiresVersion(..) => Fault::Old,
        _ => Fault::Other,
    }
}

#[cfg(test)]
mod tests;
