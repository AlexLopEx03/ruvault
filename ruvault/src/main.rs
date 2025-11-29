mod commands;
mod crypto;
mod storage;
mod utils;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ruvault", version = "0.3.0", author = "AlexLopEx03")]
#[command(about = "Local credentials manager")]
struct Cli{
    #[command(subcommand)]
    command: Commands
}

#[derive(Subcommand)]
enum Commands{
    Init,
    List,
    Add{
        service: String
    },
    Get{
        service: String
    },
    Remove{
        service: String
    },
    ChangeMaster,
    GeneratePassword
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init {  } => {
            commands::init();
        }
        Commands::List {  } => {
            commands::list();
        }
        Commands::Add { service } => {
            commands::add(&service);
        }
        Commands::Get { service } => {
            commands::get(&service);
        }
        Commands::Remove { service } => {
            commands::remove(&service);
        }
        Commands::ChangeMaster {  } => {
            commands::change_master();
        }
        Commands::GeneratePassword {  } => {
            commands::generate_password();
        }
    }
}
