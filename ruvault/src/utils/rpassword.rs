use std::io::{self, Write};
use rpassword::read_password;

pub fn read_master_password() -> io::Result<String>{
    print!("Introduce the master password: ");
    io::stdout().flush()?;
    let master_password = read_password()?;
    Ok(master_password)
}