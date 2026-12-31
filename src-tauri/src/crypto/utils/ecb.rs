use ::aes::Aes256;
use ::aes::cipher::{BlockDecrypt, BlockEncrypt, generic_array::GenericArray};

pub fn encrypt(cipher: &Aes256, data: &mut [u8]) {
    for chunk in data.chunks_mut(16) {
        let block = GenericArray::from_mut_slice(chunk);
        cipher.encrypt_block(block);
    }
}

pub fn decrypt(cipher: &Aes256, data: &mut [u8]) {
    for chunk in data.chunks_exact_mut(16) {
        let block = GenericArray::from_mut_slice(chunk);
        cipher.decrypt_block(block);
    }
}