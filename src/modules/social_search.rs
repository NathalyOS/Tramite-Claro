use serde::{Deserialize, Serialize};
use anyhow::Result;
use reqwest::Client;
use std::time::Duration;
use sha2::{Sha256, Digest};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialProfile {
    pub platform: String,
    pub url: String,
    pub username: Option<String>,
    pub exists: bool,
    pub last_checked: String,
}

pub struct SocialSearcher {
    client: Client,
}

impl SocialSearcher {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent("Mozilla/5.0 (compatible; EmailOSINT/1.0)")
            .build()
            .unwrap();
        
        Self { client }
    }
    
    /// Busca el correo en múltiples plataformas sociales
    pub async fn search(&self, email: &str) -> Result<Vec<SocialProfile>> {
        let mut profiles = Vec::new();
        
        // Generar posibles nombres de usuario del email
        let usernames = self.generate_usernames(email);
        
        // Buscar en plataformas principales
        for username in usernames.iter() {
            // GitHub
            if let Some(profile) = self.check_github(username).await {
                profiles.push(profile);
            }
            
            // Twitter/X (búsqueda limitada sin API)
            if let Some(profile) = self.check_twitter(username).await {
                profiles.push(profile);
            }
            
            // LinkedIn (búsqueda limitada)
            if let Some(profile) = self.check_linkedin(username).await {
                profiles.push(profile);
            }
        }
        
        // Gravatar (usa el email directamente)
        if let Some(profile) = self.check_gravatar(email).await {
            profiles.push(profile);
        }
        
        Ok(profiles)
    }
    
    /// Genera posibles nombres de usuario a partir del email
    fn generate_usernames(&self, email: &str) -> Vec<String> {
        let mut usernames = Vec::new();
        
        if let Some(local_part) = email.split('@').next() {
            usernames.push(local_part.to_string());
            
            // Variaciones comunes
            usernames.push(local_part.replace('.', ""));
            usernames.push(local_part.replace('-', ""));
            usernames.push(local_part.replace('_', ""));
            
            // Primera parte si hay puntos
            if let Some(first) = local_part.split('.').next() {
                usernames.push(first.to_string());
            }
        }
        
        usernames
    }
    
    /// Verifica existencia en GitHub
    async fn check_github(&self, username: &str) -> Option<SocialProfile> {
        let url = format!("https://api.github.com/users/{}", username);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(SocialProfile {
                    platform: "GitHub".to_string(),
                    url: format!("https://github.com/{}", username),
                    username: Some(username.to_string()),
                    exists: true,
                    last_checked: chrono::Utc::now().to_rfc3339(),
                })
            }
            _ => None,
        }
    }
    
    /// Verifica existencia en Twitter/X
    async fn check_twitter(&self, username: &str) -> Option<SocialProfile> {
        // Nota: Sin API de Twitter, solo verificamos si la URL responde
        let url = format!("https://twitter.com/{}", username);
        
        match self.client.head(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(SocialProfile {
                    platform: "Twitter/X".to_string(),
                    url: url.clone(),
                    username: Some(username.to_string()),
                    exists: true,
                    last_checked: chrono::Utc::now().to_rfc3339(),
                })
            }
            _ => None,
        }
    }
    
    /// Verifica existencia en LinkedIn
    async fn check_linkedin(&self, username: &str) -> Option<SocialProfile> {
        let url = format!("https://www.linkedin.com/in/{}", username);
        
        match self.client.head(&url).send().await {
            Ok(response) if response.status().as_u16() != 404 => {
                Some(SocialProfile {
                    platform: "LinkedIn".to_string(),
                    url: url.clone(),
                    username: Some(username.to_string()),
                    exists: true,
                    last_checked: chrono::Utc::now().to_rfc3339(),
                })
            }
            _ => None,
        }
    }
    
    /// Verifica si existe Gravatar para el email
    async fn check_gravatar(&self, email: &str) -> Option<SocialProfile> {
        let hash = self.gravatar_hash(email);
        let url = format!("https://www.gravatar.com/avatar/{}?d=404", hash);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(SocialProfile {
                    platform: "Gravatar".to_string(),
                    url: format!("https://www.gravatar.com/{}", hash),
                    username: None,
                    exists: true,
                    last_checked: chrono::Utc::now().to_rfc3339(),
                })
            }
            _ => None,
        }
    }
    
    /// Genera hash MD5 para Gravatar
    fn gravatar_hash(&self, email: &str) -> String {
        let email = email.trim().to_lowercase();
        let mut hasher = Sha256::new();
        hasher.update(email.as_bytes());
        let result = hasher.finalize();
        hex::encode(result)
    }
    
    /// Busca en servicios de verificación de email públicos
    pub async fn check_public_records(&self, email: &str) -> Vec<String> {
        let mut records = Vec::new();
        
        // Verificar si aparece en registros PGP públicos
        if self.check_pgp_keyserver(email).await {
            records.push("PGP Key Server".to_string());
        }
        
        records
    }
    
    /// Verifica en servidores de claves PGP
    async fn check_pgp_keyserver(&self, email: &str) -> bool {
        let url = format!(
            "https://keys.openpgp.org/vks/v1/by-email/{}",
            email
        );
        
        match self.client.get(&url).send().await {
            Ok(response) => response.status().is_success(),
            _ => false,
        }
    }
}

impl Default for SocialSearcher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_generate_usernames() {
        let searcher = SocialSearcher::new();
        let usernames = searcher.generate_usernames("john.doe@example.com");
        
        assert!(usernames.contains(&"john.doe".to_string()));
        assert!(usernames.contains(&"johndoe".to_string()));
    }
    
    #[test]
    fn test_gravatar_hash() {
        let searcher = SocialSearcher::new();
        let hash = searcher.gravatar_hash("test@example.com");
        assert!(!hash.is_empty());
    }
    
    #[tokio::test]
    async fn test_search() {
        let searcher = SocialSearcher::new();
        let result = searcher.search("test@example.com").await;
        assert!(result.is_ok());
    }
}
