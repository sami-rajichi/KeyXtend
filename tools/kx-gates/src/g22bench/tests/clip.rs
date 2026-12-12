//! Tests of a clip played over and over for the trial's long take: whole blocks of its sound, cycled to the length
//! asked, in a fresh WAV file of the same format.

use super::super::clip::{length_ms, repeated};
use super::{BITS, BLOCK, FLOAT, RATE, chunk, wav};

/// A byte rate of one byte a ms, so a length in ms is a size in bytes.
const BYTE_RATE: u32 = 1_000;

/// A mono float format body with `byte_rate` and `block` as given, the two fields a repeat reads.
fn fmt(byte_rate: u32, block: u16) -> Vec<u8> {
    [
        &FLOAT.to_le_bytes()[..],
        &1_u16.to_le_bytes(),
        &RATE.to_le_bytes(),
        &byte_rate.to_le_bytes(),
        &block.to_le_bytes(),
        &BITS.to_le_bytes(),
    ]
    .concat()
}

/// A WAV file of `fmt`, the `before` chunks, then `data`.
fn wave(fmt: &[u8], before: &[Vec<u8>], data: &[u8]) -> Vec<u8> {
    let mut body = b"WAVE".to_vec();
    body.extend(chunk(b"fmt ", fmt));
    for c in before {
        body.extend(c);
    }
    body.extend(chunk(b"data", data));
    chunk(b"RIFF", &body)
}

#[test]
fn a_clip_repeats_until_it_lasts_the_length_asked() {
    let sound: Vec<u8> = (1..=8).collect();
    let long = repeated(&wave(&fmt(BYTE_RATE, BLOCK), &[], &sound), 20).expect("a WAV file");
    let want: Vec<u8> = sound.iter().copied().cycle().take(20).collect();
    assert_eq!(long, wave(&fmt(BYTE_RATE, BLOCK), &[], &want));
    assert_eq!(length_ms(&long), Some(20));
}

#[test]
fn a_repeat_keeps_whole_blocks_and_only_the_format_and_the_sound() {
    let block = 6;
    let sound: Vec<u8> = (1..=10).collect();
    let list = chunk(b"LIST", b"abc");
    let long = repeated(&wave(&fmt(BYTE_RATE, block), &[list], &sound), 20).expect("a WAV file");
    let want: Vec<u8> = sound[..6].iter().copied().cycle().take(18).collect();
    assert_eq!(long, wave(&fmt(BYTE_RATE, block), &[], &want));
}

#[test]
fn a_shipped_shape_clip_repeats_to_the_ms() {
    let second = usize::try_from(RATE).unwrap() * usize::from(BLOCK);
    let long = repeated(&wav(second, &[]), 30_300).expect("a WAV file");
    assert_eq!(length_ms(&long), Some(30_300));
}

#[test]
fn anything_but_a_wav_with_a_whole_block_of_sound_has_no_repeat() {
    let some = [1; 8];
    assert_eq!(repeated(b"not a wav file at all", 20), None);
    let short = wave(&fmt(BYTE_RATE, BLOCK), &[], &some[..3]);
    assert_eq!(repeated(&short, 20), None, "less than a block");
    let blockless = wave(&fmt(BYTE_RATE, 0), &[], &some);
    assert_eq!(repeated(&blockless, 20), None, "no block size");
    let flat = wave(&fmt(0, BLOCK), &[], &some);
    assert_eq!(repeated(&flat, 20), None, "no byte rate");
}
