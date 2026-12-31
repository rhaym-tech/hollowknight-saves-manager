use super::*;
use ::aes::Aes256;
use ::aes::cipher::{KeyInit, generic_array::GenericArray};

const AES_KEY: &str = "UKu52ePUBwetZ9wNX88o54dnfKRu0T1l";

fn get_cipher() -> Aes256 {
    let key = GenericArray::from_slice(AES_KEY.as_bytes());
    Aes256::new(&key)
}

pub fn encrypt(bytes: &[u8]) -> Vec<u8> {
    let pad_value = 16 - (bytes.len() % 16);
    let pad_len = bytes.len() + pad_value;

    let mut padded = vec![pad_value as u8; pad_len];
    padded[..bytes.len()].copy_from_slice(bytes);

    let cipher = get_cipher();
    ecb::encrypt(&cipher, &mut padded);

    padded
}

pub fn decrypt(data: &[u8]) -> Vec<u8> {
    let mut data = data.to_vec();
    let cipher = get_cipher();

    super::ecb::decrypt(&cipher, &mut data);

    if let Some(&pad_value) = data.last() {
        let pad_len = pad_value as usize;
        if pad_len <= data.len() {
            data.truncate(data.len() - pad_len);
        }
    }

    data
}