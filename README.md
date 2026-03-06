# PageIndex: Rust CLI

A fast, memory-safe, and vector-less Reasoning-based Retrieval-Augmented Generation (RAG) tool written in Rust. It is inspired by the innovative tree-based semantic navigation approach pioneered by [VectifyAI/PageIndex](https://github.com/VectifyAI/PageIndex). 

By intelligently building a hierarchical Table of Contents (ToC) from your documents and using an LLM to "reason" and traverse that ToC instead of querying a massive chunked vector database, this tool delivers highly explicit and accurate generation text.

## Features
- **Vector-less RAG**: No embeddings, no vector databases. Entirely reasoning-driven.
- **Embedded Storage**: Uses local `sqlite` (`rusqlite`) for the underlying structure.
- **Dynamic Ingestion**:
  - `Markdown` and Plain Text (`.md`, `.txt`)
  - Supported PDF text extraction (`.pdf`)
  - Direct Archive Extraction (`.zip`)
  - Recursive Directory parsing.
- **Multi-Provider LLM Integration**: Natively hooks into major LLMs:
  - OpenAI (GPT-4)
  - Google Gemini (native `v1beta` HTTP REST fallback via Reqwest for Gemini-2.5-Flash)
  - Anthropic Claude
  - Grok & Custom Endpoints 

## Installation & Building

Make sure you have [Rust and Cargo installed](https://rustup.rs/), then compile the release binary:

```bash
cargo build --release
```

The compiled binary will be placed at `target/release/pageindex`. You can copy this anywhere in your PATH for system-wide access.

## Usage Guide

The CLI expects a provider (`--provider`) and your API Key (`--api-key`). You can also export these as environment variables (`AI_PROVIDER`, `AI_API_KEY`, `AI_API_BASE`).

### 1. Ingesting Documents
Before testing any RAG queries, you need to "ingest" your documents. This will parse your files, split them up, generate LLM-summaries for the hierarchy, and save them into a local `index.db` SQLite file.

**Ingest a single PDF file (using Gemini):**
```bash
pageindex --provider Gemini --api-key <YOUR_API_KEY> ingest --path "book.pdf"
```

**Ingest an entire directory folder:**
```bash
pageindex --provider openai --api-key <YOUR_API_KEY> ingest --path "./my_documents/"
```

*By default, the ingestion saves to `index.db` in your current directory. You can target a specific database using `--db my_custom_index.db`.*

### 2. Querying the Database
Once the `index.db` is populated with the node trees, you can ask questions against it.

**Query with Claude:**
```bash
pageindex --provider Claude --api-key <YOUR_API_KEY> query --query "What are the rules of contracts discussed in this book?"
```

**Query using environment variables:**
```bash
export AI_PROVIDER="openai"
export AI_API_KEY="sk-..."

pageindex query --query "Summarize chapter 3."
```

## Supported Providers & Fallbacks
When you specify a provider, the system applies the optimal native LLM integration.

- `openai`: Uses `gpt-4o`
- `gemini`: Uses `gemini-2.5-flash` natively via Google GenAI REST.
- `claude`: Uses `claude-3-haiku-20240307` natively via Anthropic REST.
- `grok` / `custom`: Routes via standard OpenAI-compatible proxies. 
