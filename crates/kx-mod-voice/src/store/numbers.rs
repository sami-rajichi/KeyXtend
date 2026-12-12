//! The numbers' blobs, each a mark and a version, then its rows: the counts by day, model and device, a cloud
//! service's too; the card checks by card, driver and file fingerprint, with each one's clip language beside them;
//! Compare's runs by language and set text. They hold ids and numbers, never a text.

mod checks;
mod scores;
mod tags;

use std::collections::BTreeMap;

use kx_module_api::Zeroizing;
use kx_module_api::ports::{CardId, Fingerprint};

use super::codec::{self, Bad, Mark, Reader};
use crate::counts::{Bucket, Counts, Tally};
#[cfg(test)]
pub(crate) use checks::{CHECKS_MARK, LANGS_MARK};
pub(crate) use checks::{decode_checks, decode_langs, encode_checks, encode_langs, named};
#[cfg(test)]
pub(crate) use scores::{PLACED_MARK, SCORES_MARK};
pub(crate) use scores::{decode_placed, decode_scores, encode_placed, encode_scores};
use tags::{device, model, put_device, put_model};

/// Each numbers form's version, the byte after each mark; a newer one is never read or written over.
pub(crate) const VERSION: u8 = 1;
/// What starts the counts' blob.
pub(crate) const COUNTS_MARK: Mark = *b"KXVC";

/// `counts` as bytes.
pub(crate) fn encode_counts(counts: &Counts) -> Zeroizing<Vec<u8>> {
    codec::encode(|w| {
        w.head(COUNTS_MARK, VERSION);
        w.count(counts.rows().len());
        for (bucket, tally) in counts.rows() {
            w.date(bucket.date);
            put_model(w, &bucket.model);
            put_device(w, &bucket.device);
            w.u32(tally.dictations);
            w.u64(tally.sound_ms);
            w.u64(tally.wait_ms);
        }
    })
}

/// The counts in `bytes`; a bucket written twice is `Damaged`.
pub(crate) fn decode_counts(bytes: &[u8]) -> Result<Counts, Bad> {
    let mut r = Reader::new(bytes);
    r.head(COUNTS_MARK, VERSION)?;
    let mut rows = BTreeMap::new();
    for _ in 0..r.count()? {
        let date = r.date()?;
        let model = model(&mut r)?;
        let device = device(&mut r)?;
        let (dictations, sound_ms, wait_ms) = (r.u32()?, r.u64()?, r.u64()?);
        let tally = Tally {
            dictations,
            sound_ms,
            wait_ms,
        };
        let bucket = Bucket {
            date,
            model,
            device,
        };
        if rows.insert(bucket, tally).is_some() {
            return Err(Bad::Damaged);
        }
    }
    r.end()?;
    Ok(Counts::new(rows))
}

fn card(r: &mut Reader<'_>) -> Result<CardId, Bad> {
    CardId::new(r.text()?).ok_or(Bad::Damaged)
}

fn print(r: &mut Reader<'_>) -> Result<Fingerprint, Bad> {
    Fingerprint::from_hex(r.text()?).ok_or(Bad::Damaged)
}
