//! The frames between the keyboard and its worker processes, the worker's command words and exit codes, and the backup
//! box's facts, one copy for both sides (ADR-0004, ADR-0034 decision 5, ADR-0038, ADR-0042, ADR-0047, ADR-0056,
//! ADR-0111). A frame has a fixed header and a payload capped by its kind, and every field is checked before it is
//! trusted or a buffer is allocated.

#![forbid(unsafe_code)]

mod ask;
mod code;
mod command;
mod error;
mod fetch;
mod frame;
pub mod gate;
mod limits;
mod net;
mod news;
mod pick;
mod record;
mod reply;
pub mod rules;
mod vault;
mod version;
mod voice;
mod wiped;
mod wire;

pub use ask::Ask;
pub use code::{Codec, Fault, Why};
pub use command::{
    CLEAN_EXIT, FETCH_JOB, MAX_PIXELS_FLAG, MEDIA_JOB, NET_JOB, NEWS_JOB, PICK_JOB, RECORD_JOB,
    REFUSED_EXIT, SOUND_FLAG, VAULT_JOB, VOICE_JOB,
};
pub use error::IpcError;
pub use fetch::ask::FetchAsk;
pub use fetch::note::FetchNote;
pub use fetch::{FetchFault, part_path};
pub use limits::snip::{
    BGRX_BYTES, MAX_ENCODE_BYTES, MAX_FILE_NAME_BYTES, MAX_VIDEO_MS, MP4_EXT, PNG_EXT, SNIP_FPS,
    SNIP_MAX_MIN, SNIP_MIN_FREE_MB, SNIP_RECORD_MB, SNIP_SHOT_MB, SNIP_SPEEDS,
};
pub use limits::{
    BOX_EXT, BOX_MARK, BOX_NAME, BOX_PARTS, BOX_VERSION, DECODE_BYTES, MAX_AES_ROUNDS, MAX_ASK_LEN,
    MAX_BOX_BYTES, MAX_BOX_WORK, MAX_ENTRIES, MAX_ENTRIES_BYTES, MAX_FIELD_BYTES, MAX_FIELD_CHARS,
    MAX_FIELDS, MAX_IMAGE_BYTES, MAX_KDF_BYTES, MAX_KDF_LANES, MAX_KDF_PASSES, MAX_KEEPASS_BYTES,
    MAX_LOCKED_BYTES, MAX_PARTS, MAX_PASSWORD_BYTES, MAX_PNG_BYTES, MAX_RECIPIENT_BYTES,
    MAX_REPLY_LEN, MAX_RGBA_BYTES, MAX_SIDE, MIN_BOX_WORK, NOTEBOOK_PART, READ_TIMES, RGBA_BYTES,
    VAULT_MEMORY_MB, VERSION, png_most,
};
pub use limits::{
    HTTPS, LEVEL_HZ, MAX_DEVICES, MAX_HOST_BYTES, MAX_HOSTS, MAX_LANGS, MAX_MODEL_BYTES,
    MAX_NAME_BYTES, MAX_PATH_BYTES, MAX_PERCENT, MAX_PIECES, MAX_RECORD_BYTES, MAX_SOUND_BYTES,
    MAX_SOUND_MS, MAX_SOUND_PIECES, MAX_SPEECH_PIECES, MAX_TAG_BYTES, MAX_TEXT_BYTES,
    MAX_URL_BYTES, MAX_URLS, MIB, MS_PER_S, NEWS_BYTES, PAD_MS, PART_EXT, PIECE_S, RECORD_MAX_S,
    SAMPLE_BYTES, SHA256_BYTES, SILENCE_STOP_S, SOUND_BYTES_PER_S, SOUND_HZ, STALL_S, THREADS,
};
pub use limits::{
    MAX_ADMIN, MAX_FIXED, MAX_KEY_BYTES, MAX_NET_REPLY_BYTES, MAX_NET_RUN_TEXT_BYTES,
    MAX_NET_TEXT_BYTES, NET_AT_ONCE, NET_MAX_MB, NET_MAX_S, NET_PACE_S, NET_PER_MIN, NET_RENEW_S,
    NET_TEST_TRIES, NET_TRIES, NET_TRY_WAITS, NET_UPLOAD_TIMES, NET_WAIT_S, piece_bytes,
};
pub use net::ask::NetAsk;
pub use net::code::ShapeCode;
pub use net::note::NetNote;
pub use net::{
    NetCall, NetFault, NetField, NetForm, NetHeader, NetLimits, NetOwn, NetRun, NetShape,
};
pub use news::NewsFault;
pub use news::ask::NewsAsk;
pub use news::reply::NewsReply;
pub use pick::FileKind;
pub use pick::ask::PickAsk;
pub use pick::reply::PickReply;
pub use record::ask::RecordAsk;
pub use record::note::RecordNote;
pub use record::{Area, RecordEnd, RecordFault, Switch};
pub use reply::Reply;
pub use vault::ask::VaultAsk;
pub use vault::reply::VaultReply;
pub use vault::{BoxPart, Dropped, KeepassEntry, KeepassField};
pub use version::AppVersion;
pub use voice::ask::VoiceAsk;
pub use voice::note::VoiceNote;
pub use voice::{Device, DeviceKind, Model, Setup, SoundPiece, Stage, Target, VoiceFault};
pub use wiped::Wiped;

/// The code a port refuses with where the system has it not built yet: `E_NOTIMPL`'s bits, which the absent
/// adapters and the worker's absent dialogs share (P15).
pub const NOT_BUILT: u32 = 0x8000_4001;

#[cfg(test)]
mod tests;
