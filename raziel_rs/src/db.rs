use crate::token_tracker::TaskTokenUsage;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct RazielDB {
    conn: Mutex<Connection>,
}

impl RazielDB {
    pub fn new() -> Result<Self, rusqlite::Error> {
        let conn = match Connection::open("raziel.db") {
            Ok(c) => c,
            Err(_) => {
                // Fallback to in-memory if disk access is restricted/fails
                Connection::open_in_memory()?
            }
        };

        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                email TEXT,
                name TEXT,
                is_premium INTEGER,
                credits REAL DEFAULT 0
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS api_keys (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                provider TEXT NOT NULL,
                encrypted_key TEXT NOT NULL,
                model TEXT,
                is_active INTEGER DEFAULT 1,
                created_at INTEGER
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS token_usage (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id TEXT,
                task_id TEXT,
                total_tokens INTEGER,
                input_tokens INTEGER,
                output_tokens INTEGER,
                duration_ms INTEGER,
                timestamp INTEGER
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS errors (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                task TEXT,
                error_message TEXT,
                analysis TEXT,
                resolved INTEGER DEFAULT 0,
                created_at INTEGER
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id TEXT,
                description TEXT,
                status TEXT,
                auto_accept INTEGER DEFAULT 0,
                created_at INTEGER
            )",
            [],
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn store_api_key(
        &self,
        provider: &str,
        key: &str,
        model: &str,
    ) -> Result<(), rusqlite::Error> {
        let encrypted = self
            .encrypt_key(key)
            .map_err(|e| rusqlite::Error::InvalidParameterName(e))?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO api_keys (provider, encrypted_key, model, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![provider, encrypted, model, timestamp],
        )?;
        Ok(())
    }

    pub fn get_api_keys(&self) -> Result<Vec<(String, String, String)>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT provider, encrypted_key, model FROM api_keys WHERE is_active = 1")?;
        let keys = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(keys)
    }

    pub fn save_token_usage(
        &self,
        user_id: &str,
        usage: &TaskTokenUsage,
    ) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO token_usage (user_id, task_id, total_tokens, input_tokens, output_tokens, duration_ms, timestamp) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                user_id,
                usage.task_id,
                usage.total_tokens as i64,
                usage.input_tokens as i64,
                usage.output_tokens as i64,
                usage.duration_ms as i64,
                usage.timestamp,
            ],
        )?;
        Ok(())
    }

    pub fn record_error(&self, task: &str, error: &str) -> Result<(), rusqlite::Error> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO errors (task, error_message, created_at) VALUES (?1, ?2, ?3)",
            params![task, error, timestamp],
        )?;
        Ok(())
    }

    pub fn update_error_analysis(
        &self,
        error_id: i64,
        analysis: &str,
    ) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE errors SET analysis = ?1, resolved = 1 WHERE id = ?2",
            params![analysis, error_id],
        )?;
        Ok(())
    }

    pub fn get_unresolved_errors(&self) -> Result<Vec<(i64, String, String)>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT id, task, error_message FROM errors WHERE resolved = 0")?;
        let errors = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(errors)
    }

    fn encrypt_key(&self, key: &str) -> Result<String, String> {
        let mut hasher = Sha256::new();
        hasher.update(b"raziel_secret_key_2024");
        let key_bytes: [u8; 32] = hasher.finalize().into();

        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_bytes));
        let nonce_bytes = [0u8; 12];
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, key.as_bytes())
            .map_err(|e| e.to_string())?;

        Ok(BASE64.encode(ciphertext))
    }
}
