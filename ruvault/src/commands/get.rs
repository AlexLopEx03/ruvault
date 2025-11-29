use crate::{
    storage::load_vault,
    utils::rpassword::read_master_password
};
use crate::utils::loader;
use zeroize::Zeroize;

pub fn get(service: &str){
    let mut master_password = read_master_password().unwrap_or_else(|_|{
        eprintln!("Failed to read master password");
        std::process::exit(1);
    });
    
    let loader = loader();

    let (vault, _, _) = load_vault(&master_password);
    master_password.zeroize();

    loader.finish();

    vault.entries.iter().find(|entry| entry.service == service).map(|entry|{
        println!("Service: {}", entry.service);
        for(i, account) in entry.accounts.iter().enumerate(){
            println!("Account {}: user={}, password={}",
                i + 1,
                account.user.as_deref().unwrap_or("<no user>"),
                account.password
            )
        }
    }).unwrap_or_else(|| println!("No accounts found for service '{}'", service));
}