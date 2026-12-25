const MAX_SCAN_SIZE: usize = 1024;

static MAGIC_NUMBERS: [&[u8]; 2] = [b"%PDF", b"\x89PNG"];

/// Cheap heuristic for whether a byte buffer looks binary.
pub fn is_binary(buffer: &[u8]) -> bool {
    let scan_size = buffer.len().min(MAX_SCAN_SIZE);

    if buffer[..scan_size].contains(&0) {
        return true;
    }

    MAGIC_NUMBERS.iter().any(|magic| buffer.starts_with(magic))
}

/// Decode source bytes as UTF-8, falling back to lossy decoding for text files in
/// legacy encodings instead of discarding them.
pub fn decode_text(buffer: &[u8]) -> Option<String> {
    if is_binary(buffer) {
        return None;
    }

    Some(match std::str::from_utf8(buffer) {
        Ok(content) => content.to_owned(),
        Err(_) => String::from_utf8_lossy(buffer).into_owned(),
    })
}
