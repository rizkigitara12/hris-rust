//! State aplikasi: pool database, sesi in-memory, dan pembatas percobaan login.

use chrono::{DateTime, Duration, Local};
use hris_db::Db;
use rand::RngCore;
use rand::rngs::OsRng;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: i64,
    pub csrf: String,
    pub expires_at: DateTime<Local>,
}

#[derive(Debug)]
struct Attempt {
    count: u32,
    window_start: Instant,
}

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    sessions: Arc<RwLock<HashMap<String, Session>>>,
    attempts: Arc<Mutex<HashMap<String, Attempt>>>,
}

impl AppState {
    pub fn new(db: Db) -> Self {
        Self {
            db,
            sessions: Arc::new(RwLock::new(HashMap::new())),
            attempts: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create_session(&self, user_id: i64) -> (String, Session) {
        let id = random_token(32);
        let session = Session {
            user_id,
            csrf: random_token(24),
            expires_at: Local::now() + Duration::hours(8),
        };
        if let Ok(mut sessions) = self.sessions.write() {
            sessions.insert(id.clone(), session.clone());
        }
        (id, session)
    }

    pub fn session(&self, id: &str) -> Option<Session> {
        let mut sessions = self.sessions.write().ok()?;
        let session = sessions.get(id).cloned()?;
        if session.expires_at <= Local::now() {
            sessions.remove(id);
            return None;
        }
        Some(session)
    }

    pub fn remove_session(&self, id: &str) {
        if let Ok(mut sessions) = self.sessions.write() {
            sessions.remove(id);
        }
    }

    /// Maksimal 5 percobaan per email dalam 5 menit.
    pub fn login_allowed(&self, email: &str) -> bool {
        let attempts = match self.attempts.lock() {
            Ok(attempts) => attempts,
            Err(_) => return false,
        };
        match attempts.get(email) {
            Some(attempt) => {
                if attempt.window_start.elapsed().as_secs() > 300 {
                    true
                } else {
                    attempt.count < 5
                }
            }
            None => true,
        }
    }

    pub fn record_failure(&self, email: &str) {
        if let Ok(mut attempts) = self.attempts.lock() {
            let entry = attempts.entry(email.to_string()).or_insert(Attempt {
                count: 0,
                window_start: Instant::now(),
            });
            if entry.window_start.elapsed().as_secs() > 300 {
                entry.count = 0;
                entry.window_start = Instant::now();
            }
            entry.count += 1;
        }
    }

    pub fn clear_failures(&self, email: &str) {
        if let Ok(mut attempts) = self.attempts.lock() {
            attempts.remove(email);
        }
    }
}

pub fn random_token(bytes: usize) -> String {
    let mut buffer = vec![0u8; bytes];
    OsRng.fill_bytes(&mut buffer);
    let mut out = String::with_capacity(bytes * 2);
    for byte in buffer {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}
