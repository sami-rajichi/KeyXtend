//! Windows' own contrast themes, for the high-contrast tests and the drawn checks, so there is one copy.

use kx_platform::ui::SysColors;

/// Windows' own contrast themes as Microsoft Learn publishes them ("Contrast themes"), not read from this PC: each
/// set's `RRGGBB` values in `SysColors`' order, the window and its text, Highlight and its text, a button and its
/// text, then disabled text.
pub(crate) const WINDOWS: [(&str, &str); 6] = [
    (
        "Aquatic",
        "202020 FFFFFF 8EE3F0 263B50 202020 FFFFFF A6A6A6",
    ),
    ("Desert", "FFFAEF 3D3D3D 903909 FFF5E3 FFFAEF 202020 676767"),
    ("Dusk", "2D3236 B6F6F0 A1BFDE 212D3B 2D3236 B6F6F0 A6A6A6"),
    (
        "Night sky",
        "000000 FFFFFF D6B4FD 2B2B2B 000000 FFEE32 A6A6A6",
    ),
    (
        "High Contrast White",
        "FFFFFF 000000 37006E FFFFFF FFFFFF 000000 600000",
    ),
    (
        "High Contrast Black",
        "000000 FFFFFF 1AEBFF 000000 000000 FFFFFF 3FF23F",
    ),
];

/// The system colours written as `hex`, in `WINDOWS`' order.
pub(crate) fn set(hex: &str) -> SysColors {
    let rgba = |h: &str| {
        let [_, r, g, b] = u32::from_str_radix(h, 16).expect("hex").to_be_bytes();
        [r, g, b, u8::MAX]
    };
    let c: Vec<[u8; 4]> = hex.split(' ').map(rgba).collect();
    SysColors {
        window: c[0],
        window_text: c[1],
        highlight: c[2],
        highlight_text: c[3],
        button: c[4],
        button_text: c[5],
        gray_text: c[6],
    }
}
