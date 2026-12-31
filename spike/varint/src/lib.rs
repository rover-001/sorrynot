/// Encodes `val` as an unsigned LEB128 varint into `out`.
/// Returns the number of bytes written, or `None` if `out` is too small.
pub fn encode_varint(mut val: u64, out: &mut [u8]) -> Option<usize> {
    let mut i: usize = 0;
    loop {
        if i >= out.len() {
            return None;
        }
        let byte = (val & 0x7f) as u8;
        val >>= 7;
        if val == 0 {
            out[i] = byte;
            return Some(i + 1);
        } else {
            out[i] = byte | 0x80;
            i += 1;
        }
    }
}

/// Decodes an unsigned LEB128 varint from `buf`.
/// Returns `Some((value, bytes_read))` on success, or `None` if truncated or overflowing `u64`.
pub fn decode_varint(buf: &[u8]) -> Option<(u64, usize)> {
    let mut result: u64 = 0;
    let mut shift: u32 = 0;
    let mut i: usize = 0;
    while i < buf.len() {
        let byte = buf[i];
        let payload = (byte & 0x7f) as u64;
        if shift == 63 && payload > 1 {
            return None;
        }
        result |= payload << shift;
        if (byte & 0x80) == 0 {
            return Some((result, i + 1));
        }
        if shift >= 63 {
            return None;
        }
        shift += 7;
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{decode_varint, encode_varint};

    #[test]
    fn roundtrip() {
        let vals = [0u64, 1, 127, 128, 300, 16383, 16384, u32::MAX as u64, u64::MAX];
        for &v in &vals {
            let mut buf = [0u8; 10];
            let n = encode_varint(v, &mut buf).unwrap();
            assert_eq!(decode_varint(&buf[..n]), Some((v, n)));
        }
    }

    #[test]
    fn errors() {
        let mut small = [0u8; 1];
        assert_eq!(encode_varint(128, &mut small), None);
        assert_eq!(decode_varint(&[]), None);
        assert_eq!(decode_varint(&[0x80]), None);
    }
}
