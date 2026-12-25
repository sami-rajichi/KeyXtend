//! A sealed place in memory whose content is another one as soon as its module starts again, so each picture finds the
//! lists that it needs and the module before it saves into its own.

use super::pose::held;
use kx_crypto::{MemoryShelf, MemoryStore, NoDiskRoom};
use kx_module_api::ports::{BlobName, Room, SealedError, SealedShelf, SealedStore};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// What the module that runs has, and what the next one finds.
pub struct Swap<T: ?Sized> {
    now: Mutex<Arc<T>>,
    next: Mutex<Option<Arc<T>>>,
}

impl<T: ?Sized> Swap<T> {
    /// It with `first` for the module that starts first.
    pub fn new(first: Arc<T>) -> Self {
        Self {
            now: Mutex::new(first),
            next: Mutex::new(None),
        }
    }

    /// Has the module find `next` when it starts again.
    pub fn fill(&self, next: Arc<T>) {
        *held(&self.next) = Some(next);
    }

    /// The module that started last found all that it was given.
    pub fn found(&self) -> bool {
        held(&self.next).is_none()
    }

    /// What the module that runs has.
    fn now(&self) -> Arc<T> {
        Arc::clone(&held(&self.now))
    }

    /// A module starts: what it finds.
    fn starts(&self) -> Arc<T> {
        if let Some(next) = held(&self.next).take() {
            *held(&self.now) = next;
        }
        self.now()
    }
}

/// The clipboard history's shelf; a start is where it lists the folders.
pub struct Shelf(pub Arc<Swap<MemoryShelf>>);

impl SealedShelf for Shelf {
    fn load(&self, folder: &BlobName, name: &BlobName) -> Result<Option<Vec<u8>>, SealedError> {
        self.0.now().load(folder, name)
    }

    fn save(&self, folder: &BlobName, name: &BlobName, bytes: &[u8]) -> Result<(), SealedError> {
        self.0.now().save(folder, name, bytes)
    }

    fn remove(&self, folder: &BlobName, name: &BlobName) -> Result<(), SealedError> {
        self.0.now().remove(folder, name)
    }

    fn drop_folder(&self, folder: &BlobName) -> Result<(), SealedError> {
        self.0.now().drop_folder(folder)
    }

    fn folders(&self) -> Result<Vec<BlobName>, SealedError> {
        self.0.starts().folders()
    }

    fn names(&self, folder: &BlobName) -> Result<Vec<BlobName>, SealedError> {
        self.0.now().names(folder)
    }

    fn room(&self) -> Result<Room, SealedError> {
        self.0.now().room()
    }
}

/// Quick-fill's store; a start is where it reads.
pub struct Notes(pub Arc<Swap<MemoryStore>>);

impl SealedStore for Notes {
    fn load(&self, name: &BlobName) -> Result<Option<Vec<u8>>, SealedError> {
        self.0.starts().load(name)
    }

    fn save(&self, name: &BlobName, bytes: &[u8]) -> Result<(), SealedError> {
        self.0.now().save(name, bytes)
    }
}

/// An empty shelf that asks no disk.
pub fn shelf() -> MemoryShelf {
    MemoryShelf::new(PathBuf::new(), Box::new(NoDiskRoom))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> BlobName {
        BlobName::new(text).expect("a name")
    }

    #[test]
    fn a_store_changes_only_when_its_module_starts_again() {
        let (old, next) = (Arc::new(MemoryStore::new()), Arc::new(MemoryStore::new()));
        next.save(&name("a"), b"next").expect("kept");
        let swap = Arc::new(Swap::new(Arc::clone(&old)));
        let notes = Notes(Arc::clone(&swap));
        assert_eq!(notes.load(&name("a")), Ok(None));
        swap.fill(next);
        notes.save(&name("b"), b"last").expect("kept");
        assert_eq!(old.load(&name("b")), Ok(Some(b"last".to_vec())), "its own");
        assert!(!swap.found());
        assert_eq!(notes.load(&name("a")), Ok(Some(b"next".to_vec())));
        assert_eq!((swap.found(), notes.load(&name("b"))), (true, Ok(None)));
    }

    #[test]
    fn a_shelf_changes_only_where_its_module_lists_it() {
        let (day, blob) = (name("day"), name("a"));
        let next = shelf();
        next.save(&day, &blob, b"next").expect("kept");
        let swap = Arc::new(Swap::new(Arc::new(shelf())));
        let made = Shelf(Arc::clone(&swap));
        swap.fill(Arc::new(next));
        assert_eq!(made.names(&day), Ok(Vec::new()));
        assert_eq!(made.folders(), Ok(vec![day.clone()]));
        assert_eq!(made.load(&day, &blob), Ok(Some(b"next".to_vec())));
        assert_eq!(made.remove(&day, &blob), Ok(()));
        assert_eq!(made.names(&day), Ok(Vec::new()));
    }
}
