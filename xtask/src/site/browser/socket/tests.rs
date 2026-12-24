use std::io::Cursor;

use super::*;

const YES: &str = "HTTP/1.1 101 Switching\r\nUpgrade: websocket\r\n\r\n";

/// A browser's end that says what it was given, and keeps what it was sent.
struct Other {
    says: Cursor<Vec<u8>>,
    heard: Vec<u8>,
}

impl Read for Other {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.says.read(into)
    }
}

impl Write for Other {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.heard.extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A socket whose other end answers `answer`, then sends `frames`.
fn socket(answer: &str, frames: &[&[u8]]) -> io::Result<Socket<Other>> {
    let says = Cursor::new([answer.as_bytes(), &frames.concat()].concat());
    let heard = Vec::new();
    Socket::open(Other { says, heard }, 9, "/x")
}

/// What `text` looks like on its way, after the opening words.
fn sent(text: &str) -> Vec<u8> {
    let mut open = socket(YES, &[]).unwrap();
    let start = open.stream.get_ref().heard.len();
    open.send(text).unwrap();
    open.stream.get_ref().heard[start..].to_vec()
}

#[test]
fn it_opens_with_a_plain_request_and_takes_only_a_yes() {
    let open = socket(YES, &[]).unwrap();
    let asked = String::from_utf8(open.stream.get_ref().heard.clone()).unwrap();
    assert!(asked.starts_with("GET /x HTTP/1.1\r\n"), "{asked}");
    assert!(asked.ends_with("\r\n\r\n"), "{asked}");
    assert!(socket("HTTP/1.1 403 Forbidden\r\n\r\n", &[]).is_err());
    assert!(socket("HTTP/1.1 101 Switching\r\n", &[]).is_err());
}

#[test]
fn a_message_goes_out_masked_with_the_shortest_length() {
    let short = sent("abc");
    assert_eq!(short[..2], [LAST | TEXT, MASKED | 3]);
    assert_eq!(short[2..6], MASK);
    let plain: Vec<u8> = short[6..].iter().zip(MASK).map(|(b, m)| b ^ m).collect();
    assert_eq!(plain, b"abc");
    let longest = 125_u8;
    let text = "x".repeat(usize::from(longest));
    assert_eq!(sent(&text)[1], MASKED | longest);
    assert_eq!(sent(&"x".repeat(126))[1..4], [MASKED | TWO, 0, 126]);
    let long = sent(&"x".repeat(70_000));
    assert_eq!(long[1], MASKED | EIGHT);
    assert_eq!(long[2..10], 70_000_u64.to_be_bytes());
}

#[test]
fn a_message_in_parts_of_any_length_reads_as_one() {
    let long = vec![b'y'; 300];
    let frames: [&[u8]; 6] = [
        &[TEXT, 1, b'a'],
        // A ping between the parts.
        &[LAST | 0x9, 1, b'?'],
        &[0, TWO, 1, 44],
        &long,
        &[LAST, EIGHT, 0, 0, 0, 0, 0, 0, 0, 1],
        b"b",
    ];
    let got = socket(YES, &frames).unwrap().next().unwrap();
    assert_eq!(got, format!("a{}b", "y".repeat(300)));
}

#[test]
fn a_close_or_a_cut_message_is_an_error() {
    assert!(socket(YES, &[&[LAST | CLOSE, 0]]).unwrap().next().is_err());
    assert!(
        socket(YES, &[&[LAST | TEXT, 5, b'a']])
            .unwrap()
            .next()
            .is_err()
    );
    assert!(socket(YES, &[]).unwrap().next().is_err());
}
