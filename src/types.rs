use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: i64,          // Database ID
    pub filename: String,
    pub original_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,           // Custom node ID (e.g. "root", "1", "1.1")
    pub doc_id: i64,
    pub parent_id: Option<String>,
    pub title: String,
    pub summary: Option<String>,
    pub text_content: Option<String>, // Actual chunk text (only on leaf nodes)
    pub start_index: Option<i64>,
    pub end_index: Option<i64>,
}
