//! Compare's results' two blobs (Compare texts design, decision 3): the first text's runs in the first form, which
//! older builds read as their one set text, and beside them the other texts' runs with their places, which older
//! builds never open.

use kx_module_api::Zeroizing;
use kx_module_api::ports::fits_iso;

use super::{VERSION, card, print};
use crate::counts::{Board, Score, Scores};
use crate::store::codec::{self, Bad, Mark, Reader, Writer};

/// What starts the first text's runs' blob.
pub(crate) const SCORES_MARK: Mark = *b"KXVS";
/// What starts the blob of the other texts' runs.
pub(crate) const PLACED_MARK: Mark = *b"KXVP";
/// The first text's place, which the first form leaves unwritten.
const FIRST: u8 = 0;

/// The first text's runs of `scores`, in the form older builds read.
pub(crate) fn encode_scores(scores: &Scores) -> Zeroizing<Vec<u8>> {
    let first: Vec<&Board> = (scores.boards().iter())
        .filter(|b| b.text == FIRST)
        .collect();
    codec::encode(|w| {
        w.head(SCORES_MARK, VERSION);
        w.count(first.len());
        for board in &first {
            put_board(w, board);
        }
    })
}

/// The runs in `bytes`, each of the first text; a language that is no ISO code is `Damaged`.
pub(crate) fn decode_scores(bytes: &[u8]) -> Result<Vec<Board>, Bad> {
    let mut r = Reader::new(bytes);
    r.head(SCORES_MARK, VERSION)?;
    let boards = (0..r.count()?)
        .map(|_| board(&mut r, FIRST))
        .collect::<Result<_, _>>()?;
    r.end()?;
    Ok(boards)
}

/// The other texts' runs of `scores`, each after its place.
pub(crate) fn encode_placed(scores: &Scores) -> Zeroizing<Vec<u8>> {
    let placed: Vec<&Board> = (scores.boards().iter())
        .filter(|b| b.text != FIRST)
        .collect();
    codec::encode(|w| {
        w.head(PLACED_MARK, VERSION);
        w.count(placed.len());
        for board in &placed {
            w.u8(board.text);
            put_board(w, board);
        }
    })
}

/// The runs in `bytes`, each with its place; a language that is no ISO code is `Damaged`.
pub(crate) fn decode_placed(bytes: &[u8]) -> Result<Vec<Board>, Bad> {
    let mut r = Reader::new(bytes);
    r.head(PLACED_MARK, VERSION)?;
    let one = |r: &mut Reader<'_>| {
        let text = r.u8()?;
        board(r, text)
    };
    let boards = (0..r.count()?)
        .map(|_| one(&mut r))
        .collect::<Result<_, _>>()?;
    r.end()?;
    Ok(boards)
}

/// One run's language, day, device and numbers: the first form's board.
fn put_board(w: &mut Writer, board: &Board) {
    w.text(&board.lang);
    w.date(board.day);
    w.flag(board.auto);
    w.flag(board.card.is_some());
    if let Some(card) = &board.card {
        w.text(card.as_str());
    }
    w.count(board.scores.len());
    board.scores.iter().for_each(|score| put_score(w, score));
}

/// The board `put_board` wrote, of the text at `text`.
fn board(r: &mut Reader<'_>, text: u8) -> Result<Board, Bad> {
    let lang = r.text()?;
    if !fits_iso(lang) {
        return Err(Bad::Damaged);
    }
    let (lang, day, auto) = (lang.to_owned(), r.date()?, r.flag()?);
    let card = if r.flag()? { Some(card(r)?) } else { None };
    let n = r.count()?;
    let scores = (0..n).map(|_| score(r)).collect::<Result<_, _>>()?;
    Ok(Board {
        lang,
        text,
        day,
        auto,
        card,
        scores,
    })
}

fn put_score(w: &mut Writer, score: &Score) {
    w.text(&score.model.hex());
    w.flag(score.wrong.is_some());
    w.u16(score.wrong.unwrap_or_default());
    w.u16(score.words);
    w.u32(score.wait_ms);
    w.u32(score.mb);
}

fn score(r: &mut Reader<'_>) -> Result<Score, Bad> {
    let model = print(r)?;
    let (counted, wrong) = (r.flag()?, r.u16()?);
    let (words, wait_ms, mb) = (r.u16()?, r.u32()?, r.u32()?);
    Ok(Score {
        model,
        wrong: counted.then_some(wrong),
        words,
        wait_ms,
        mb,
    })
}
