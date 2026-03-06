use crate::db::Db;
use crate::llm::LlmClient;
use crate::types::Node;
use anyhow::Result;
use std::path::Path;
use std::fs;
use walkdir::WalkDir;

pub async fn run_ingest(path: &str, db_path: &str, provider: &str, api_key: Option<String>, api_base: Option<String>) -> Result<()> {
    let db = Db::new(db_path)?;
    // The model is not configurable in CLI for ingest right now, we can default to gpt-4o for summarization
    let model = match provider {
        "claude" => "claude-3-haiku-20240307",
        "gemini" => "gemini-2.5-flash",
        _ => "gpt-4o",
    };
    let llm = LlmClient::new(provider, model, api_key, api_base);

    let input_path = Path::new(path);
    if !input_path.exists() {
        anyhow::bail!("Path does not exist: {}", path);
    }

    if input_path.is_file() {
        if path.ends_with(".zip") {
            ingest_zip(input_path, &db, &llm).await?;
        } else {
            ingest_file(input_path, &db, &llm).await?;
        }
    } else if input_path.is_dir() {
        ingest_directory(input_path, &db, &llm).await?;
    }

    Ok(())
}

async fn ingest_file(path: &Path, db: &Db, llm: &LlmClient) -> Result<()> {
    let filename = path.file_name().unwrap().to_string_lossy().to_string();
    
    let text = if filename.to_lowercase().ends_with(".pdf") {
        println!("Extracting PDF text from: {}", filename);
        match pdf_extract::extract_text(path) {
            Ok(t) => t,
            Err(e) => {
                println!("Failed to read PDF {}: {}", filename, e);
                return Ok(());
            }
        }
    } else {
        match fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => {
                println!("Skipping binary or unreadable file: {}", filename);
                return Ok(());
            }
        }
    };

    println!("Ingesting file: {}", filename);
    let doc_id = db.insert_document(&filename, path.to_str().unwrap_or(""))?;

    // Create a root node for the document
    let root_node_id = "root".to_string();
    let root_summary = llm.summarize_section(&filename, &text.chars().take(2000).collect::<String>()).await?;
    
    let root_node = Node {
        id: root_node_id.clone(),
        doc_id,
        parent_id: None,
        title: filename.clone(),
        summary: Some(root_summary),
        text_content: None,
        start_index: None,
        end_index: None,
    };
    db.insert_node(&root_node)?;

    // Simplified chunking: chunk by double newlines for now.
    // In a real implementation, we'd parse markdown # headers into a tree.
    let chunks: Vec<&str> = text.split("\n\n").filter(|s| !s.trim().is_empty()).collect();
    
    for (i, chunk) in chunks.iter().enumerate() {
        let node_id = format!("root.{}", i);
        let node = Node {
            id: node_id,
            doc_id,
            parent_id: Some(root_node_id.clone()),
            title: format!("Section {}", i),
            summary: None,
            text_content: Some(chunk.to_string()),
            start_index: None,
            end_index: None,
        };
        db.insert_node(&node)?;
    }

    Ok(())
}

async fn ingest_directory(path: &Path, db: &Db, llm: &LlmClient) -> Result<()> {
    println!("Ingesting directory: {:?}", path);
    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() && !p.to_string_lossy().ends_with(".zip") {
            let _ = ingest_file(p, db, llm).await;
        }
    }
    Ok(())
}

async fn ingest_zip(path: &Path, db: &Db, llm: &LlmClient) -> Result<()> {
    println!("Extracting zip: {:?}", path);
    let file = fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let temp_dir = std::env::temp_dir().join("pageindex_temp_zip");
    fs::create_dir_all(&temp_dir)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(path) => temp_dir.join(path),
            None => continue,
        };

        if file.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p)?;
                }
            }
            let mut outfile = fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }

    ingest_directory(&temp_dir, db, llm).await?;

    // Cleanup
    fs::remove_dir_all(temp_dir)?;

    Ok(())
}
