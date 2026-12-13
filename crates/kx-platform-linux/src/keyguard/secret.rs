//! The Secret Service side of the key guard, over `oo7`'s D-Bus client on the desk's one worker. The bus and the service
//! open once a run, on the first call; the login collection is read only while unlocked, and none is made, so no prompt
//! shows.

use super::desk::Desk;
use super::{Fault, SHIPPED, Table, WrapKey, opened, sealed, wrap_key};
use kx_crypto::{GuardError, KEY_LEN, KeyGuard, OsRandom, Zeroizing};
use kx_module_api::ports::Random;
use oo7::Secret;
use oo7::dbus::{Collection, Error, Service, ServiceError};
use oo7::zbus::{self, DBusError, connection};
use std::sync::LazyLock;

/// The worker's state: the Secret Service, once its first call opens it.
#[derive(Debug, Default)]
struct Link(Option<Service>);

/// The one worker for the run; a thread that cannot start leaves the guard unavailable.
static DESK: LazyLock<Option<Desk<Link>>> =
    LazyLock::new(|| Desk::start(SHIPPED.as_ref()?.wait()).ok());

/// The key guard on Linux: a wrap key kept by the Secret Service for this user, which never shows a prompt.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxKeyGuard;

impl KeyGuard for LinuxKeyGuard {
    fn wrap(&self, key: &[u8]) -> Result<Vec<u8>, GuardError> {
        let (table, desk) = parts()?;
        let wrap = desk.ask(move |link| zbus::block_on(kept_or_made(link, table)))?;
        sealed(&wrap, table.aad.as_bytes(), key)
    }

    fn unwrap(&self, wrapped: &[u8]) -> Result<Zeroizing<Vec<u8>>, GuardError> {
        let (table, desk) = parts()?;
        let keys = desk.ask(move |link| zbus::block_on(kept(link, table)))?;
        opened(&keys, table.aad.as_bytes(), wrapped)
    }
}

/// The shipped table and the worker, when both are there.
fn parts() -> Result<(&'static Table, &'static Desk<Link>), GuardError> {
    let table = SHIPPED.as_ref().ok_or(GuardError::Unavailable)?;
    let desk = DESK.as_ref().ok_or(GuardError::Unavailable)?;
    Ok((table, desk))
}

/// Every wrap key the Secret Service keeps for us.
async fn kept(link: &mut Link, table: &Table) -> Result<Vec<WrapKey>, Fault> {
    let collection = unlocked(service(link, table).await?, table).await?;
    keys_in(&collection, table).await
}

/// The first wrap key kept for us, or a new one, made and kept; the one worker never makes two.
async fn kept_or_made(link: &mut Link, table: &Table) -> Result<WrapKey, Fault> {
    let collection = unlocked(service(link, table).await?, table).await?;
    match keys_in(&collection, table).await {
        Ok(keys) => keys.into_iter().next().ok_or(Fault::NoItem),
        Err(Fault::NoItem) => made(&collection, table).await,
        Err(other) => Err(other),
    }
}

/// The run's Secret Service, opened on the first call over a session bus whose calls wait the table's time at most.
async fn service<'a>(link: &'a mut Link, table: &Table) -> Result<&'a Service, Fault> {
    if link.0.is_none() {
        let bus = connection::Builder::session()
            .method_timeout(table.wait())
            .build()
            .await
            .map_err(|e| bus_fault(&e, table))?;
        let service = Service::new_with_connection(&bus).await;
        link.0 = Some(service.map_err(|e| fault(&e, table))?);
    }
    link.0.as_ref().ok_or(Fault::Other)
}

/// The login collection, when it is there and unlocked.
async fn unlocked(service: &Service, table: &Table) -> Result<Collection, Fault> {
    let found = service.with_alias(&table.collection).await;
    let collection = found
        .map_err(|e| fault(&e, table))?
        .ok_or(Fault::NoCollection)?;
    if collection.is_locked().await.map_err(|e| fault(&e, table))? {
        return Err(Fault::Locked);
    }
    Ok(collection)
}

/// The wrap keys our items in `collection` hold; an item that will not read means a locked one, never a reason to make
/// another, while one holding no key is skipped.
async fn keys_in(collection: &Collection, table: &Table) -> Result<Vec<WrapKey>, Fault> {
    let items = collection
        .search_items(&table.attributes)
        .await
        .map_err(|e| fault(&e, table))?;
    let mut keys = Vec::new();
    for item in &items {
        let secret = item.secret().await.map_err(|_| Fault::Locked)?;
        keys.extend(wrap_key(secret.as_bytes()));
    }
    if keys.is_empty() {
        Err(Fault::NoItem)
    } else {
        Ok(keys)
    }
}

/// A new random wrap key from the app's random source, kept in `collection` under our attributes; it never replaces an
/// item.
async fn made(collection: &Collection, table: &Table) -> Result<WrapKey, Fault> {
    let mut key: WrapKey = Box::new(Zeroizing::new([0; KEY_LEN]));
    OsRandom.fill(&mut key[..]).map_err(|_| Fault::Other)?;
    let secret = Secret::blob(&key[..]);
    collection
        .create_item(&table.label, &table.attributes, secret, false, None)
        .await
        .map_err(|e| fault(&e, table))?;
    Ok(key)
}

/// What `e` means for the guard.
fn fault(e: &Error, table: &Table) -> Fault {
    match e {
        Error::Service(ServiceError::IsLocked(_)) => Fault::Locked,
        Error::Dismissed => Fault::Dismissed,
        Error::ZBus(bus) | Error::Service(ServiceError::ZBus(bus)) => bus_fault(bus, table),
        _ => Fault::Other,
    }
}

/// What a bus error means: no bus, or none of the bus's answers for a missing service, is `NoService`.
fn bus_fault(e: &zbus::Error, table: &Table) -> Fault {
    let named = |name: &str| table.no_service.iter().any(|n| n == name);
    match e {
        zbus::Error::Address(_) | zbus::Error::InputOutput(_) | zbus::Error::Handshake(_) => {
            Fault::NoService
        }
        zbus::Error::FDO(fdo) if named(fdo.name().as_str()) => Fault::NoService,
        zbus::Error::MethodError(name, ..) if named(name.as_str()) => Fault::NoService,
        _ => Fault::Other,
    }
}

#[cfg(test)]
mod tests;
