use pageindex::cli::{Cli, Commands};
use pageindex::ingest::run_ingest;
use pageindex::query::run_query;
use clap::Parser;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Ingest { path, db } => {
            run_ingest(&path, &db, &cli.provider, cli.api_key, cli.api_base).await?;
        }
        Commands::Query { query, model, db } => {
            run_query(&query, &db, &model, &cli.provider, cli.api_key, cli.api_base).await?;
        }
    }

    Ok(())
}
