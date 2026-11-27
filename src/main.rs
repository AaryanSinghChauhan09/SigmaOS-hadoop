#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-hadoop", about = "Apache Hadoop cluster and HDFS management for SigmaOS")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-hadoop: no entries configured."),
        Commands::Status => println!("sigmaos-hadoop: ready."),
    }
}
