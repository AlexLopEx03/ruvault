use crate::crypto;
use crate::utils::Vault;
use serde_json;

pub fn load_vault(master_password: &str) -> (Vault, [u8; 32], [u8; 16]){
    let file_data = std::fs::read("vault.dat").expect("Failed to read vault");
    if file_data.len() < 16 + 12 + 1{
        panic!("Vault file corrupt");
    }

    let mut salt = [0u8; 16];
    salt.copy_from_slice(&file_data[..16]);

    let encrypted = &file_data[16..];
    let key = crypto::derive_key(master_password.as_bytes(), &salt);
    let decrypted = crypto::decrypt(encrypted, &key).expect("Failed to decrypt vault");

    let vault: Vault = serde_json::from_slice(&decrypted).expect("Failed to parse vault json");

    (vault, key, salt)
}

pub fn save_vault(vault: &Vault, key: &[u8; 32], salt: &[u8; 16]){
    let serialized = serde_json::to_vec(vault).expect("Failed to serialize vault");
    let cipher_text = crypto::encrypt(&serialized, key);

    let mut file_data = Vec::new();
    file_data.extend_from_slice(salt);
    file_data.extend_from_slice(&cipher_text);

    std::fs::write("vault.dat", file_data).expect("Failed to write vault");
}