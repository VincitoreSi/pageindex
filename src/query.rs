use crate::db::Db;
use crate::llm::LlmClient;
use anyhow::Result;

pub async fn run_query(query: &str, db_path: &str, model: &str, provider: &str, api_key: Option<String>, api_base: Option<String>) -> Result<()> {
    let db = Db::new(db_path)?;
    let llm = LlmClient::new(provider, model, api_key, api_base);

    println!("Executing Vectorless RAG query...");

    // Basic implementation: grab all documents and their leaf nodes.
    // In a fully featured Tree-Reasoning implementation, the Agent would
    // navigate node summaries iteratively instead of loading everything.
    let doc = db.get_latest_document()?;
    if let Some(d) = doc {
        println!("Searching within document: {}", d.filename);
        
        let mut context = String::new();
        let mut nodes_to_process = db.get_nodes_by_parent(d.id, None)?;
        
        while let Some(node) = nodes_to_process.pop() {
            if let Some(text) = &node.text_content {
                context.push_str(&format!("Section {}:\n{}\n", node.title, text));
            }
            
            // Add all children of this node to be processed
            let children = db.get_nodes_by_parent(d.id, Some(&node.id))?;
            nodes_to_process.extend(children);
        }
        
        if context.is_empty() {
            println!("No context found in database.");
            return Ok(());
        }

        let answer = llm.answer_query(query, &context).await?;
        println!("\nAnswer:\n{}", answer);

    } else {
        println!("No documents found in the database. Please ingest first.");
    }

    Ok(())
}
