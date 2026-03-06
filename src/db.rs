use rusqlite::{Connection, Result};
use crate::types::{Document, Node};

pub struct Db {
    conn: Connection,
}

impl Db {
    /// Initialize a new database connection and create tables if they don't exist
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS documents (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                filename TEXT NOT NULL,
                original_path TEXT NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS nodes (
                id TEXT NOT NULL,
                doc_id INTEGER NOT NULL,
                parent_id TEXT,
                title TEXT NOT NULL,
                summary TEXT,
                text_content TEXT,
                start_index INTEGER,
                end_index INTEGER,
                PRIMARY KEY (id, doc_id),
                FOREIGN KEY(doc_id) REFERENCES documents(id)
            )",
            [],
        )?;

        Ok(())
    }

    pub fn insert_document(&self, filename: &str, path: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO documents (filename, original_path) VALUES (?1, ?2)",
            (filename, path),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn insert_node(&self, node: &Node) -> Result<()> {
        self.conn.execute(
            "INSERT INTO nodes (id, doc_id, parent_id, title, summary, text_content, start_index, end_index)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            (
                &node.id,
                &node.doc_id,
                &node.parent_id,
                &node.title,
                &node.summary,
                &node.text_content,
                &node.start_index,
                &node.end_index,
            ),
        )?;
        Ok(())
    }

    pub fn get_latest_document(&self) -> Result<Option<Document>> {
        let mut stmt = self.conn.prepare("SELECT id, filename, original_path FROM documents ORDER BY id DESC LIMIT 1")?;
        let mut rows = stmt.query([])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Document {
                id: row.get(0)?,
                filename: row.get(1)?,
                original_path: row.get(2)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_document(&self, doc_id: i64) -> Result<Option<Document>> {
        let mut stmt = self.conn.prepare("SELECT id, filename, original_path FROM documents WHERE id = ?1")?;
        let mut rows = stmt.query([doc_id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Document {
                id: row.get(0)?,
                filename: row.get(1)?,
                original_path: row.get(2)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_nodes_by_parent(&self, doc_id: i64, parent_id: Option<&str>) -> Result<Vec<Node>> {
        let mut stmt;
        let mut rows = if let Some(pid) = parent_id {
            stmt = self.conn.prepare("SELECT id, doc_id, parent_id, title, summary, text_content, start_index, end_index FROM nodes WHERE doc_id = ?1 AND parent_id = ?2")?;
            stmt.query(rusqlite::params![doc_id, pid])?
        } else {
            stmt = self.conn.prepare("SELECT id, doc_id, parent_id, title, summary, text_content, start_index, end_index FROM nodes WHERE doc_id = ?1 AND parent_id IS NULL")?;
            stmt.query(rusqlite::params![doc_id])?
        };

        let mut nodes = Vec::new();
        while let Some(row) = rows.next()? {
            nodes.push(Node {
                id: row.get(0)?,
                doc_id: row.get(1)?,
                parent_id: row.get(2)?,
                title: row.get(3)?,
                summary: row.get(4)?,
                text_content: row.get(5)?,
                start_index: row.get(6)?,
                end_index: row.get(7)?,
            });
        }
        Ok(nodes)
    }

    pub fn get_node(&self, doc_id: i64, node_id: &str) -> Result<Option<Node>> {
        let mut stmt = self.conn.prepare("SELECT id, doc_id, parent_id, title, summary, text_content, start_index, end_index FROM nodes WHERE doc_id = ?1 AND id = ?2")?;
        let mut rows = stmt.query(rusqlite::params![doc_id, node_id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Node {
                id: row.get(0)?,
                doc_id: row.get(1)?,
                parent_id: row.get(2)?,
                title: row.get(3)?,
                summary: row.get(4)?,
                text_content: row.get(5)?,
                start_index: row.get(6)?,
                end_index: row.get(7)?,
            }))
        } else {
            Ok(None)
        }
    }
}
