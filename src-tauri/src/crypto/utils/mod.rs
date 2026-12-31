pub mod aes;
pub mod ecb;

const C_SHARP_HEADER: [u8; 22] = [
    0, 1, 0, 0, 0, 255, 255, 255, 255, 1, 0, 0, 0, 0, 0, 0, 0, 6, 1, 0, 0, 0
];

pub fn generate_length_prefixed_string(length: usize) -> Vec<u8> {
    let mut length = length.min(0x7FFFFFFF); // clamp to i32 max
    let mut bytes = Vec::new();

    for _ in 0..4 {
        if (length >> 7) != 0 {
            bytes.push((length & 0x7F | 0x80) as u8);
            length >>= 7;
        } else {
            bytes.push((length & 0x7F) as u8);
            length >>= 7;
            break;
        }
    }

    if length != 0 {
        bytes.push(length as u8);
    }

    bytes
}

pub fn add_header(bytes: &[u8]) -> Vec<u8> {
    let length_data = generate_length_prefixed_string(bytes.len());

    let mut new_bytes = Vec::with_capacity(bytes.len() + length_data.len() + C_SHARP_HEADER.len() + 1);

    new_bytes.extend_from_slice(&C_SHARP_HEADER);
    new_bytes.extend_from_slice(&length_data);
    new_bytes.extend_from_slice(bytes);
    new_bytes.push(11); // ending byte

    new_bytes
}

pub fn remove_header(bytes: &[u8]) -> Vec<u8> {
    // step0: avoid trouble with short inputs
    if bytes.len() <= C_SHARP_HEADER.len() + 1 {
        return Vec::new();
    }

    // step1: Remove fixed C# header (start) and the ending byte (end)
    // FIX: Slice from AFTER the header to END - 1
    let slice = &bytes[C_SHARP_HEADER.len()..bytes.len() - 1];

    // step2: removing length prefixed string header
    let mut len_count = 0;
    for (_i, &byte) in slice.iter().enumerate().take(5) {
        len_count += 1;
        if (byte & 0x80) == 0 {
            break;
        }
    }

    // Safety check: prevent panic if header was malformed
    if len_count > slice.len() {
        return Vec::new();
    }

    // step3: returning what's left
    slice[len_count..].to_vec()
}
