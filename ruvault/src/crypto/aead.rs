use rand::RngCore;
use rand::rngs::OsRng;
use aes_gcm::{Aes256Gcm, Key, KeyInit, Nonce};
use aes_gcm::aead::Aead;

pub fn encrypt(plain_text: &[u8], key_bytes: &[u8; 32]) -> Vec<u8>{
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key_bytes));

    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);

    let cipher_text = cipher.encrypt(Nonce::from_slice(&nonce), plain_text).expect("Encryption failed");

    [nonce.to_vec(), cipher_text].concat()
}
pub fn decrypt(data: &[u8], key_bytes: &[u8; 32]) -> Result<Vec<u8>, aes_gcm::Error>{
    if data.len() < 12{
        return  Err(aes_gcm::Error) 
    }
    
    let (nonce, cipher_text) = data.split_at(12);
    let cipher= Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key_bytes));

    cipher.decrypt(Nonce::from_slice(nonce), cipher_text)
}