//! The pictures, the calendar, the backup boxes and their places, where the system has no worker or drive reading yet.

use kx_module_api::ports::{
    BoxConfig, BoxError, BoxPart, BoxRun, Boxes, Calendar, Date, DibAsk, EncodeAsk, Found,
    KeepassImport, LocalTime, Opened, Padlock, PictureAsk, PictureConfig, PictureError, PictureRun,
    Pictures, Pixels, Place, PlaceError, PlaceState, Places,
};
use kx_module_api::{Redacted, Secret};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// No picture worker: each picture fails and is not asked again.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPictures;

impl Pictures for NoPictures {
    fn open(&self, _: PictureConfig) -> Box<dyn PictureRun> {
        Box::new(NoPictures)
    }
}

impl PictureRun for NoPictures {
    fn draw(&mut self, _: PictureAsk) -> Result<Pixels, PictureError> {
        Err(PictureError::Gone)
    }

    fn dib(&mut self, _: DibAsk) -> Result<Redacted<Vec<u8>>, PictureError> {
        Err(PictureError::Gone)
    }

    fn encode(&mut self, _: EncodeAsk) -> Result<Redacted<Vec<u8>>, PictureError> {
        Err(PictureError::Gone)
    }
}

/// No time zone is read: the wall time is UTC's, and a clock before 1970 reads as its start.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoCalendar;

impl Calendar for NoCalendar {
    fn now(&self) -> LocalTime {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let ms = i64::try_from(since.as_millis()).unwrap_or(i64::MAX);
        LocalTime::at(ms, 0).unwrap_or(LocalTime {
            unix_ms: 0,
            date: Date::EPOCH,
            hour: 0,
            minute: 0,
            offset_min: 0,
        })
    }
}

/// No vault worker: each box call fails.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoBoxes;

impl Boxes for NoBoxes {
    fn start(&self, _: BoxConfig) -> Box<dyn BoxRun> {
        Box::new(NoBoxes)
    }
}

impl BoxRun for NoBoxes {
    fn padlock(&mut self, _: &Secret, _: u8) -> Result<Padlock, BoxError> {
        Err(BoxError::Failed)
    }

    fn seal(&mut self, _: &Padlock, _: &[BoxPart]) -> Result<Redacted<Vec<u8>>, BoxError> {
        Err(BoxError::Failed)
    }

    fn open(&mut self, _: &[u8], _: &Secret) -> Result<Opened, BoxError> {
        Err(BoxError::Failed)
    }

    fn check(&mut self, _: &Padlock, _: &Secret) -> Result<bool, BoxError> {
        Err(BoxError::Failed)
    }

    fn keepass(&mut self, _: &[u8], _: &Secret) -> Result<KeepassImport, BoxError> {
        Err(BoxError::Failed)
    }
}

/// No place is found or listed, and no file is read or written.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPlaces;

impl Places for NoPlaces {
    fn suggested(&self) -> Vec<Place> {
        Vec::new()
    }

    fn folders(&self, _: Option<&Path>) -> Result<Vec<Place>, PlaceError> {
        Ok(Vec::new())
    }

    fn files(&self, _: &Path, _: &str) -> Result<Vec<Place>, PlaceError> {
        Ok(Vec::new())
    }

    fn find(&self) -> Vec<Found> {
        Vec::new()
    }

    fn modified(&self, _: &Path) -> Option<i64> {
        None
    }

    fn read(&self, _: &Path, _: u64) -> Result<Redacted<Vec<u8>>, PlaceError> {
        Err(PlaceError::Io)
    }

    fn write(&self, _: &Path, _: &[u8]) -> Result<(), PlaceError> {
        Err(PlaceError::Io)
    }

    fn state(&self, _: &Path, _: u64) -> PlaceState {
        PlaceState::Missing
    }
}
