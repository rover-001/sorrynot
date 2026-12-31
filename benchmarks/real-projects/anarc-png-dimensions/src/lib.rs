/// Extracted verbatim from `/home/rover/Projects/anarc/crates/anarc-agent-client/src/mcp.rs:553-560`.
pub fn png_dimensions(png: &[u8]) -> Option<(u32, u32)> {
    if !png.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR") {
        return None;
    }
    let width = u32::from_be_bytes(png.get(16..20)?.try_into().ok()?);
    let height = u32::from_be_bytes(png.get(20..24)?.try_into().ok()?);
    (width != 0 && height != 0).then_some((width, height))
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
    }
}
