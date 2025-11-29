use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Vault{
    pub entries: Vec<VaultEntry>
}
impl Vault{
    pub fn new() -> Self {
        Vault{ 
            entries: Vec::new()
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct VaultEntry{
    pub service: String,
    pub accounts: Vec<Account>,
    // additional_info: Option<String>
}

#[derive(Serialize, Deserialize)]
pub struct Account{
    pub user: Option<String>,
    pub password: String
}