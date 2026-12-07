use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: String,
    pub action: String,
    pub target: String,
    pub user: String,
    pub ip_address: Option<String>,
    pub result: String,
}

pub struct AuditLogger {
    log_path: PathBuf,
}

impl AuditLogger {
    pub fn new() -> Result<Self> {
        let log_dir = Path::new("audit_logs");
        if !log_dir.exists() {
            std::fs::create_dir_all(log_dir)?;
        }
        
        let log_path = log_dir.join("audit.jsonl");
        
        Ok(Self { log_path })
    }
    
    pub async fn log_scan(&self, target: &str, action: &str) -> Result<()> {
        let entry = AuditEntry {
            timestamp: Utc::now().to_rfc3339(),
            action: action.to_string(),
            target: target.to_string(),
            user: Self::get_current_user(),
            ip_address: None, // Se puede implementar detección de IP
            result: "initiated".to_string(),
        };
        
        self.write_entry(&entry)?;
        Ok(())
    }
    
    pub async fn log_completion(&self, target: &str, action: &str, success: bool) -> Result<()> {
        let entry = AuditEntry {
            timestamp: Utc::now().to_rfc3339(),
            action: format!("{}_completed", action),
            target: target.to_string(),
            user: Self::get_current_user(),
            ip_address: None,
            result: if success { "success" } else { "failure" }.to_string(),
        };
        
        self.write_entry(&entry)?;
        Ok(())
    }
    
    fn write_entry(&self, entry: &AuditEntry) -> Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        
        let json = serde_json::to_string(entry)?;
        writeln!(file, "{}", json)?;
        
        Ok(())
    }
    
    fn get_current_user() -> String {
        std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| "unknown".to_string())
    }
    
    pub fn read_logs(&self) -> Result<Vec<AuditEntry>> {
        if !self.log_path.exists() {
            return Ok(Vec::new());
        }
        
        let content = std::fs::read_to_string(&self.log_path)?;
        let entries: Vec<AuditEntry> = content
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        
        Ok(entries)
    }
    
    pub fn get_recent_logs(&self, limit: usize) -> Result<Vec<AuditEntry>> {
        let mut logs = self.read_logs()?;
        logs.reverse();
        logs.truncate(limit);
        Ok(logs)
    }
}

impl Default for AuditLogger {
    fn default() -> Self {
        Self::new().expect("Failed to create audit logger")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_audit_logger() {
        let logger = AuditLogger::new().unwrap();
        let result = logger.log_scan("test@example.com", "test_scan").await;
        assert!(result.is_ok());
    }
}
