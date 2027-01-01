/// Isolated, Aeneas-friendly rewrite of `anarc`'s `png_dimensions` parser.
///
/// Rewrites `Slice::starts_with`, `Option::?`, `Result::ok`, and `bool::then_some`
/// into explicit indexing and branches so Charon + Aeneas extract pure Lean 4
/// with zero unmodeled stdlib axioms.
pub fn png_dimensions(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 {
        return None;
    }
    if png[0] != 0x89
        || png[1] != b'P'
        || png[2] != b'N'
        || png[3] != b'G'
        || png[4] != 0x0d
        || png[5] != 0x0a
        || png[6] != 0x1a
        || png[7] != 0x0a
        || png[8] != 0x00
        || png[9] != 0x00
        || png[10] != 0x00
        || png[11] != 0x0d
        || png[12] != b'I'
        || png[13] != b'H'
        || png[14] != b'D'
        || png[15] != b'R'
    {
        return None;
    }
    let width = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
    let height = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
    if width != 0 && height != 0 {
        Some((width, height))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::png_dimensions;

    #[test]
    fn valid_and_invalid() {
        let mut header = [0u8; 24];
        header[..16].copy_from_slice(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR");
        header[16..20].copy_from_slice(&800u32.to_be_bytes());
        header[20..24].copy_from_slice(&600u32.to_be_bytes());
        assert_eq!(png_dimensions(&header), Some((800, 600)));
        assert_eq!(png_dimensions(&[]), None);
        assert_eq!(png_dimensions(&header[..20]), None);
        header[16..20].copy_from_slice(&0u32.to_be_bytes());
        assert_eq!(png_dimensions(&header), None);
    }
}
