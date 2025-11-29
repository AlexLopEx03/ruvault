use crate::{
    storage::{load_vault, save_vault},
    utils::{Account, VaultEntry, rpassword::read_master_password}
};
use crate::utils::loader;
use std::io::{
    self,
    Write
};
use rpassword::read_password;
use zeroize::Zeroize;

pub fn add(service: &str){
    let mut master_password = read_master_password().unwrap_or_else(|_|{
        eprintln!("Failed to read master password");
        std::process::exit(1);
    });

    let load_vault_loader = loader();

    let (mut vault, key, salt) = load_vault(&master_password);
    master_password.zeroize();

    load_vault_loader.finish();

    print!("User (Optional): ");
    io::stdout().flush().unwrap();
    let mut user = String::new();
    io::stdin().read_line(&mut user).unwrap();
    let user_option = (!user.trim().is_empty()).then(|| user.trim().to_string());

    print!("Password: ");
    io::stdout().flush().unwrap();
    let password = read_password().expect("Failed to read password");

    let account = Account{ user: user_option, password };
    match vault.entries.iter_mut().find(|entry| entry.service == service){
        Some(entry) => entry.accounts.push(account),
        None => vault.entries.push(VaultEntry{
            service: service.to_string(),
            accounts: vec![account]
        }),
    }

    // let save_vault_loader = loader();
    save_vault(&vault, &key, &salt);
    // save_vault_loader.finish();

    println!("Account added successfully");
}