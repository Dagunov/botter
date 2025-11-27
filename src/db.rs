use rusqlite::{Connection, Result};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS owners (
                user_id INTEGER PRIMARY KEY
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS user_states (
                user_id INTEGER PRIMARY KEY,
                current_bot TEXT
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS bot_status (
                bot_name TEXT PRIMARY KEY,
                enabled BOOLEAN
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS bot_data (
                bot_name TEXT,
                key TEXT,
                value TEXT,
                PRIMARY KEY (bot_name, key)
            )",
            [],
        )?;
        Ok(Database { conn })
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            [key, value],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query([key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn add_owner(&self, user_id: i64) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO owners (user_id) VALUES (?1)",
            [user_id],
        )?;
        Ok(())
    }

    pub fn remove_owner(&self, user_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM owners WHERE user_id = ?1",
            [user_id],
        )?;
        Ok(())
    }

    pub fn is_owner(&self, user_id: i64) -> Result<bool> {
        let mut stmt = self.conn.prepare("SELECT 1 FROM owners WHERE user_id = ?1")?;
        Ok(stmt.exists([user_id])?)
    }

    pub fn get_owners(&self) -> Result<Vec<i64>> {
        let mut stmt = self.conn.prepare("SELECT user_id FROM owners")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        let mut owners = Vec::new();
        for owner in rows {
            owners.push(owner?);
        }
        Ok(owners)
    }

    pub fn clear_owners(&self) -> Result<()> {
        self.conn.execute("DELETE FROM owners", [])?;
        Ok(())
    }

    pub fn get_user_bot(&self, user_id: i64) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT current_bot FROM user_states WHERE user_id = ?1")?;
        let mut rows = stmt.query([user_id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set_user_bot(&self, user_id: i64, bot_name: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO user_states (user_id, current_bot) VALUES (?1, ?2)",
            (user_id, bot_name),
        )?;
        Ok(())
    }

    pub fn set_bot_enabled(&self, bot_name: &str, enabled: bool) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO bot_status (bot_name, enabled) VALUES (?1, ?2)",
            (bot_name, enabled),
        )?;
        Ok(())
    }

    pub fn is_bot_enabled(&self, bot_name: &str) -> Result<bool> {
        let mut stmt = self.conn.prepare("SELECT enabled FROM bot_status WHERE bot_name = ?1")?;
        let mut rows = stmt.query([bot_name])?;
        if let Some(row) = rows.next()? {
            Ok(row.get(0)?)
        } else {
            // Default to enabled if no record? Or disabled?
            // Let's assume enabled by default if not explicitly disabled, or we should initialize it.
            // For safety, let's say true unless explicitly set to false, OR we can enforce registration.
            // Let's return false if not found, implying bots must be registered/enabled.
            // Actually, the requirement says "disable/enable bot".
            // Let's assume true if not present for simplicity, or we can seed it.
            // Let's return true if not found (enabled by default).
            Ok(true)
        }
    }

    pub fn set_bot_data(&self, bot_name: &str, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO bot_data (bot_name, key, value) VALUES (?1, ?2, ?3)",
            (bot_name, key, value),
        )?;
        Ok(())
    }

    pub fn get_bot_data(&self, bot_name: &str, key: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT value FROM bot_data WHERE bot_name = ?1 AND key = ?2")?;
        let mut rows = stmt.query((bot_name, key))?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn backup<P: AsRef<Path>>(&self, dst_path: P) -> Result<()> {
        self.conn.backup(rusqlite::DatabaseName::Main, dst_path, None)
    }

    pub fn restore<P: AsRef<Path>>(&mut self, src_path: P) -> Result<()> {
        let src_conn = Connection::open(src_path)?;
        // Restore from src_conn to self.conn
        let backup = rusqlite::backup::Backup::new(&src_conn, &mut self.conn)?;
        backup.step(-1)?;
        Ok(())
    }
}
