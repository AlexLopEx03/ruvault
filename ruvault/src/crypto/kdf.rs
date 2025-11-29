use argon2::{Argon2, Params, Algorithm, Version};
use rand::rngs::OsRng;
use rand::RngCore;

pub fn generate_salt() -> [u8; 16]{
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    salt
}
pub fn derive_key(master: &[u8], salt: &[u8]) -> [u8; 32]{
    let argon2 = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(1_048_576, 8, 8, Some(32)).expect("Invalid params")
    );

    let mut key = [0u8; 32];
    argon2.hash_password_into(master, salt, &mut key).expect("Key derive fail");
    key
}