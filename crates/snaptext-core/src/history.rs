use anyhow::{ensure, Context, Result};
use image::DynamicImage;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub id: String,
    pub created_at: i64,
    pub width: u32,
    pub height: u32,
    pub text: String,
}

pub struct History {
    db: Connection,
    images: PathBuf,
}

impl History {
    pub fn open(root: &Path) -> Result<Self> {
        let images = root.join("images");
        std::fs::create_dir_all(&images)?;
        let db = Connection::open(root.join("history.db"))?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        db.execute_batch("PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS captures(id TEXT PRIMARY KEY, created_at INTEGER NOT NULL, width INTEGER NOT NULL, height INTEGER NOT NULL, text TEXT NOT NULL);
            CREATE VIRTUAL TABLE IF NOT EXISTS captures_fts USING fts5(id UNINDEXED, text, tokenize='unicode61');
            CREATE TRIGGER IF NOT EXISTS capture_insert AFTER INSERT ON captures BEGIN INSERT INTO captures_fts(id,text) VALUES(new.id,new.text); END;
            CREATE TRIGGER IF NOT EXISTS capture_delete AFTER DELETE ON captures BEGIN DELETE FROM captures_fts WHERE id=old.id; END;
            PRAGMA user_version=1;")?;
        Ok(Self { db, images })
    }

    pub fn save(&mut self, image: &DynamicImage, text: &str) -> Result<Entry> {
        crate::image_ops::validate(image)?;
        ensure!(text.len() <= 8_000_000, "Text too large");
        let entry = Entry {
            id: Uuid::new_v4().to_string(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis() as i64,
            width: image.width(),
            height: image.height(),
            text: text.to_owned(),
        };
        let path = self.image_path(&entry.id)?;
        let temporary = tempfile::NamedTempFile::new_in(&self.images)?;
        image.write_to(&mut temporary.as_file(), image::ImageFormat::Png)?;
        temporary.as_file().sync_all()?;
        let transaction = self.db.transaction()?;
        transaction.execute(
            "INSERT INTO captures VALUES(?1,?2,?3,?4,?5)",
            params![
                entry.id,
                entry.created_at,
                entry.width,
                entry.height,
                entry.text
            ],
        )?;
        temporary
            .persist(&path)
            .context("Cannot save history image")?;
        if let Err(error) = transaction.commit() {
            let _ = std::fs::remove_file(path);
            return Err(error.into());
        }
        Ok(entry)
    }

    pub fn search(&self, query: &str, limit: u32) -> Result<Vec<Entry>> {
        ensure!(query.len() <= 2000, "Search query too long");
        let terms: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .take(30)
            .map(|s| format!("\"{s}\"*"))
            .collect();
        let filtered = !query.trim().is_empty();
        if filtered && terms.is_empty() {
            return Ok(vec![]);
        }
        let sql = if filtered {
            "SELECT id,created_at,width,height,text FROM captures WHERE id IN (SELECT id FROM captures_fts WHERE captures_fts MATCH ?1) ORDER BY created_at DESC,id DESC LIMIT ?2"
        } else {
            "SELECT id,created_at,width,height,text FROM captures WHERE ?1='' ORDER BY created_at DESC,id DESC LIMIT ?2"
        };
        let mut statement = self.db.prepare(sql)?;
        let rows =
            statement.query_map(params![terms.join(" AND "), limit.clamp(1, 200)], |row| {
                Ok(Entry {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    width: row.get(2)?,
                    height: row.get(3)?,
                    text: row.get(4)?,
                })
            })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn image_path(&self, id: &str) -> Result<PathBuf> {
        let parsed = Uuid::parse_str(id).context("Invalid history identifier")?;
        ensure!(parsed.to_string() == id, "Noncanonical history identifier");
        Ok(self.images.join(format!("{id}.png")))
    }

    pub fn load(&self, id: &str) -> Result<DynamicImage> {
        let path = self.image_path(id)?;
        let exists: bool = self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM captures WHERE id=?1)",
            [id],
            |row| row.get(0),
        )?;
        ensure!(exists, "History entry not found");
        Ok(image::open(path)?)
    }

    pub fn delete(&mut self, id: &str) -> Result<()> {
        let path = self.image_path(id)?;
        let transaction = self.db.transaction()?;
        transaction.execute("DELETE FROM captures WHERE id=?1", [id])?;
        // Keep the transaction rollback possible if file removal fails.
        match std::fs::remove_file(path) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(error.into()),
        }
        transaction.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent_and_rejected_save_leaves_no_files() {
        let root = tempfile::tempdir().unwrap();
        let mut history = History::open(root.path()).unwrap();
        assert!(history.save(&DynamicImage::new_rgb8(0, 1), "bad").is_err());
        assert_eq!(
            std::fs::read_dir(root.path().join("images"))
                .unwrap()
                .count(),
            0
        );
        drop(history);
        let reopened = History::open(root.path()).unwrap();
        let version: u32 = reopened
            .db
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 1);
        assert!(reopened.search("", 10).unwrap().is_empty());
    }
}
