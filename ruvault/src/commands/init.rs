use crate::{
    crypto::{derive_key, encrypt, generate_salt},
    utils::{Vault, rpassword::read_master_password}
};
use crate::utils::loader;
use zeroize::Zeroize;

pub fn init(){
    if std::path::Path::new("vault.dat").exists(){
        println!("Vault already init");
        std::process::exit(1);
    }

    let mut master_password = read_master_password().unwrap_or_else(|error|{
        eprintln!("{}", error);
        std::process::exit(1);
    });

    let loader = loader();

    let salt = generate_salt();
    let key = derive_key(master_password.as_bytes(), &salt);
    master_password.zeroize();

    let vault = Vault::new();
    let serialized = serde_json::to_vec(&vault).expect("Failed to serialize empty vault");
    let cipher_text = encrypt(&serialized, &key);

    loader.finish();

    let mut data = Vec::new();
    data.extend_from_slice(&salt);
    data.extend_from_slice(&cipher_text);

    std::fs::write("vault.dat", data).expect("Failed to write vault");
    println!("Vault initiated successfully");
}