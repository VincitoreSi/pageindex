use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "pageindex-cli")]
#[command(about = "Vector-less Reasoning-based RAG CLI tool in Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// AI Provider to use (openai, gemini, claude, grok, custom)
    #[arg(global = true, long, env = "AI_PROVIDER", default_value = "openai")]
    pub provider: String,

    /// API Key for the AI Provider 
    #[arg(global = true, short = 'k', long, env = "AI_API_KEY")]
    pub api_key: Option<String>,

    /// API Base URL for the AI Provider (for custom or self-hosted)
    #[arg(global = true, short = 'b', long, env = "AI_API_BASE")]
    pub api_base: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Ingest a document, directory, or zip file into a database
    Ingest {
        /// Target file, directory, or zip to ingest
        #[arg(short, long)]
        path: String,
        
        /// Output sqlite DB file path
        #[arg(short, long, default_value = "index.db")]
        db: String,
    },
    /// Query an existing database using an LLM
    Query {
        /// Your question to ask the document(s)
        #[arg(short, long)]
        query: String,
        
        /// LLM Model to use for reasoning and answering
        #[arg(short, long, default_value = "gpt-4o")]
        model: String,
        
        /// Input sqlite DB file path
        #[arg(short, long, default_value = "index.db")]
        db: String,
    }
}
