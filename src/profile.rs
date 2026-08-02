use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct ProfileValue {
    pub name: String,
    pub vtype: u32,
    pub data: String, // base64
}

#[derive(Serialize, Deserialize)]
pub struct Profile {
    pub version: u32,
    pub saved_at: String,
    pub values: Vec<ProfileValue>,
}

impl Profile {
    pub fn new(values: Vec<ProfileValue>) -> Self {
        Self {
            version: 1,
            saved_at: now_string(),
            values,
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }
}

pub fn encode(data: &[u8]) -> String {
    B64.encode(data)
}

pub fn decode(data: &str) -> Result<Vec<u8>, String> {
    B64.decode(data).map_err(|e| e.to_string())
}

/// File profile đặt cạnh file exe: dễ mang theo và ổn định khi chạy từ Run key.
pub fn profile_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("profile.json")
}

pub fn now_string() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}
