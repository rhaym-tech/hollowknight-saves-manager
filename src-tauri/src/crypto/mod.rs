pub mod utils;
use crate::crypto::utils::remove_header;

mod custom_base64 {
    const BASE64_CHARS: &[u8; 65] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

    fn get_encode_byte(val: u8) -> u8 {
        BASE64_CHARS[val as usize]
    }

    fn get_decode_index(byte: u8) -> u8 {
        // Return 0 for invalid chars to mimic JS loose behavior
        BASE64_CHARS.iter().position(|&c| c == byte).map(|i| i as u8).unwrap_or(0)
    }

    pub fn encode(buffer: &[u8]) -> Vec<u8> {
        let output_len = ((buffer.len() * 4 + 2) / 3 + 3) / 4 * 4;
        let mut output = vec![0u8; output_len];
        let continuous = (buffer.len() / 3) * 3;

        for i in (0..continuous).step_by(3) {
            let k = 4 * i / 3;
            output[k] = get_encode_byte(buffer[i] >> 2);
            output[k+1] = get_encode_byte((buffer[i] & 0x03) << 4 | buffer[i+1] >> 4);
            output[k+2] = get_encode_byte((buffer[i+1] & 0x0F) << 2 | buffer[i+2] >> 6);
            output[k+3] = get_encode_byte(buffer[i+2] & 0x3F);
        }

        if continuous < buffer.len() {
            let k = 4 * continuous / 3;
            output[k] = get_encode_byte(buffer[continuous] >> 2);

            if continuous + 1 == buffer.len() {
                output[k+1] = get_encode_byte((buffer[continuous] & 0x03) << 4);
                output[k+2] = get_encode_byte(64);
            } else {
                output[k+1] = get_encode_byte((buffer[continuous] & 0x03) << 4 | buffer[continuous+1] >> 4);
                output[k+2] = get_encode_byte((buffer[continuous+1] & 0x0F) << 2);
            }
            output[k+3] = get_encode_byte(64);
        }
        output
    }

    pub fn decode(input_buffer: &[u8]) -> Vec<u8> {
        let mut buffer: Vec<u8> = input_buffer.iter()
            .map(|&b| get_decode_index(b))
            .collect();

        if let Some(p) = buffer.iter().position(|&x| x == 64) {
            buffer.truncate(p);
        }

        let output_len = 3 * buffer.len() / 4;
        let mut output = vec![0u8; output_len];
        let continuous = (buffer.len() / 4) * 4;

        for i in (0..continuous).step_by(4) {
            let k = 3 * i / 4;
            output[k] = buffer[i] << 2 | buffer[i+1] >> 4;
            output[k+1] = (buffer[i+1] & 0x0F) << 4 | buffer[i+2] >> 2;
            output[k+2] = (buffer[i+2] & 0x03) << 6 | buffer[i+3];
        }

        // FIX: Safe handling of remainders to prevent panics
        if continuous < buffer.len() {
            let k = 3 * continuous / 4;

            // Safe access using .get() to avoid out-of-bounds panic
            let b0 = *buffer.get(continuous).unwrap_or(&0);
            let b1 = *buffer.get(continuous + 1).unwrap_or(&0);
            let b2 = *buffer.get(continuous + 2).unwrap_or(&0);

            output[k] = b0 << 2 | b1 >> 4;

            if k + 1 < output_len {
                output[k+1] = (b1 & 0x0F) << 4 | b2 >> 2;
            }
        }
        output
    }
}

pub fn encrypt(json: &str) -> Vec<u8> {
    let bytes = json.as_bytes();
    let encrypted = utils::aes::encrypt(bytes);
    let base64_str = custom_base64::encode(&encrypted);
    utils::add_header(&base64_str)
}

pub fn decrypt(bytes: &[u8]) -> String {
    let no_header_bytes = remove_header(bytes);
    if no_header_bytes.is_empty() {
        return String::new();
    }

    let decoded_base64 = custom_base64::decode(&no_header_bytes);
    let decrypted = utils::aes::decrypt(&decoded_base64);

    String::from_utf8(decrypted).unwrap_or_else(|_| String::from("UTF-8 Error"))
}
