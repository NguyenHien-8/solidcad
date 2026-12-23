//! The render library's JSON, compressed by the build script (`package_inputs.rs`) and unpacked
//! on first use. Unpacking is synchronous, so a command can read the JSON on any platform.

use std::io::Read;

/// The bytes before the zlib stream: the text's length, little-endian.
const HEADER: usize = 8;

/// The text in `packed`, or why it can't be read. Never reads more than one byte past the length
/// recorded when it was packed.
pub(crate) fn unpack(packed: &[u8]) -> Result<String, String> {
    let (header, stream) = packed.split_first_chunk::<HEADER>().ok_or("built-in text has no length")?;
    let length = u64::from_le_bytes(*header);
    let mut text = String::new();
    flate2::read::ZlibDecoder::new(stream)
        .take(length.saturating_add(1))
        .read_to_string(&mut text)
        .map_err(|e| format!("built-in text can't be unpacked: {e}"))?;
    if text.len() as u64 != length {
        return Err(format!("built-in text unpacks to the wrong length (expected {length} bytes)"));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::unpack;
    use std::io::Write as _;

    #[test]
    fn a_damaged_packed_text_is_an_error() {
        let text = b"{\"id\":\"test\",\"roughness\":0.5}";
        let mut encoder = flate2::write::ZlibEncoder::new((text.len() as u64).to_le_bytes().to_vec(), flate2::Compression::best());
        encoder.write_all(text).unwrap();
        let packed = encoder.finish().unwrap();
        assert_eq!(unpack(&packed).unwrap().as_bytes(), text);
        for length in [0, 7, 8, 9, packed.len() / 2, packed.len() - 5] {
            assert!(unpack(&packed[..length]).is_err(), "cut to {length} bytes");
        }
        let length = text.len() as u64;
        for wrong in [length - 1, length + 1, 0] {
            let mut changed = packed.clone();
            changed[..8].copy_from_slice(&wrong.to_le_bytes());
            assert!(unpack(&changed).is_err(), "recorded length {wrong}");
        }
    }
}
