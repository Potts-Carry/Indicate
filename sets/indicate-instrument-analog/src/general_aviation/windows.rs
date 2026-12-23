//! The characters in the display windows of the panel radios.
//!
//! Each window has [`CELLS`] cells. The character set runs from space to
//! underscore. A window that shows dashes has no usable signal.

/// Number of characters in one window.
pub const CELLS: usize = 16;

/// The characters of one window, from left to right.
pub type Window = [u8; CELLS];

/// A window without power.
pub const DARK: Window = [b' '; CELLS];

/// Largest distance that a DME window shows, nautical miles.
const DME_NM: f32 = 389.;
/// Smallest distance that shows without tenths, nautical miles.
const WHOLE_NM: f32 = 99.95;

/// The signal that a navigation receiver uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavTuning {
    /// A frequency in kilohertz.
    Khz(u32),
    /// A label for guidance without a frequency.
    Label([u8; 6]),
}

/// Show a navigation frequency, the station and the selected course.
///
/// `ident` has zeros after a short identifier. It is all zeros without a
/// station. A chevron marks the receiver that the pilot adjusts.
#[must_use]
pub fn nav(selected: bool, tuning: NavTuning, ident: [u8; 4], course_deg: u32) -> Window {
    let mut out = DARK;
    put(&mut out, 0, chevron(selected));
    match tuning {
        NavTuning::Khz(khz) => {
            number(&mut out, 1, 3, khz / 1_000, b'0');
            put(&mut out, 4, b'.');
            number(&mut out, 5, 2, khz / 10, b'0');
        }
        NavTuning::Label(label) => write(&mut out, 1, &label),
    }
    write(&mut out, 8, &station(ident));
    number(&mut out, 13, 3, course_deg, b'0');
    out
}

/// Show the frequency of a direction finder and its beacon.
#[must_use]
pub fn adf(selected: bool, khz: u32, ident: [u8; 4]) -> Window {
    let mut out = DARK;
    put(&mut out, 0, chevron(selected));
    number(&mut out, 1, 4, khz, b' ');
    write(&mut out, 8, &station(ident));
    write(&mut out, 13, b"ADF");
    out
}

/// What a distance measuring set has found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Distance {
    /// Slant range, nautical miles.
    pub nm: f32,
    /// Rate of change of the slant range without a sign, knots.
    pub knots: f32,
}

/// Show slant range, ground speed and time to the station.
///
/// `None` shows dashes. The set derives the time from the range and the speed,
/// so the time is correct only on a track to the station.
#[must_use]
pub fn dme(distance: Option<Distance>) -> Window {
    let mut out = *b"--.-NM ---KT --M";
    let Some(Distance { nm, knots }) = distance.filter(|d| (0. ..=DME_NM).contains(&d.nm)) else {
        return out;
    };
    if nm < WHOLE_NM {
        let tenths = whole(nm * 10.);
        number(&mut out, 0, 2, tenths / 10, b' ');
        number(&mut out, 3, 1, tenths, b'0');
    } else {
        put(&mut out, 0, b' ');
        number(&mut out, 1, 3, whole(nm), b' ');
    }
    let speed = whole(knots).min(999);
    number(&mut out, 7, 3, speed, b' ');
    if speed > 0 {
        number(&mut out, 13, 2, whole(60. * nm / knots).min(99), b' ');
    }
    out
}

/// The nearest whole number. A value that is not a number gives zero.
fn whole(value: f32) -> u32 {
    (value.max(0.) + 0.5) as u32
}

const fn chevron(selected: bool) -> u8 {
    if selected { b'>' } else { b' ' }
}

fn station(ident: [u8; 4]) -> [u8; 4] {
    if ident == [0; 4] {
        *b"----"
    } else {
        ident.map(|byte| if (32..96).contains(&byte) { byte } else { b' ' })
    }
}

fn put(out: &mut Window, at: usize, byte: u8) {
    if let Some(cell) = out.get_mut(at) {
        *cell = byte;
    }
}

fn write(out: &mut Window, at: usize, text: &[u8]) {
    for (cell, byte) in out.iter_mut().skip(at).zip(text) {
        *cell = *byte;
    }
}

/// The last `digits` digits of `value`, with `pad` for the zeros before it.
fn number(out: &mut Window, at: usize, digits: usize, value: u32, pad: u8) {
    let mut rest = value;
    let cells = out.iter_mut().skip(at).take(digits).rev();
    for (i, cell) in cells.enumerate() {
        *cell = if i > 0 && rest == 0 {
            pad
        } else {
            b'0' + (rest % 10) as u8
        };
        rest /= 10;
    }
}

#[cfg(test)]
mod tests;
