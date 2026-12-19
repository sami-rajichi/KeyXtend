//! Set-up work kept with the connection it was done on, so a connection that replaces a broken one is set up again.

use super::fresh::lock;
use std::sync::{Arc, Mutex, Weak};

/// The connection the set-up was last done on, held weakly so it still closes when dropped.
pub(crate) struct Ready<C>(Mutex<Weak<C>>);

impl<C> Default for Ready<C> {
    fn default() -> Self {
        Self(Mutex::new(Weak::new()))
    }
}

impl<C> Ready<C> {
    /// `conn` once `setup` said yes for it: `setup` runs at the first use of each connection, and again after a no or
    /// an error, which `no` gives.
    ///
    /// # Errors
    /// `setup`'s error, or `no()` when it said no.
    pub(crate) fn on<E>(
        &self,
        conn: Arc<C>,
        setup: impl FnOnce(&C) -> Result<bool, E>,
        no: impl FnOnce() -> E,
    ) -> Result<Arc<C>, E> {
        let mut done = lock(&self.0);
        if !Weak::ptr_eq(&done, &Arc::downgrade(&conn)) {
            if !setup(&conn)? {
                return Err(no());
            }
            *done = Arc::downgrade(&conn);
        }
        Ok(conn)
    }
}
