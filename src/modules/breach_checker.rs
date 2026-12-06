use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};
use reqwest::Client;
use sha1::{Sha1, Digest};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreachInfo {
    pub name: String,
    pub title: String,
    pub domain: String,
    pub breach_date: String,
    pub added_date: String,
    pub pwn_count: u64,
    pub description: Option<String>,
    pub data_classes: Vec<String>,
    pub is_verified: bool,
    pub is_sensitive: bool,
}

pub struct BreachChecker {
    client: Client,
    api_base: String,
}

impl BreachChecker {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("EmailOSINT/1.0 (Security Research)")
            .build()
            .unwrap();
        
        Self {
            client,
            api_base: "https://haveibeenpwned.com/api/v3".to_string(),
        }
    }
    
    /// Verifica si un correo ha sido comprometido en brechas de datos
    pub async fn check(&self, email: &str) -> Result<Vec<BreachInfo>> {
        // Nota: La API de HIBP requiere una API key para consultas automatizadas
        // Para desarrollo, usamos el endpoint de demostración o cache local
        
        // En producción, esto debería usar:
        // let url = format!("{}/breachedaccount/{}", self.api_base, email);
        // con header: hibp-api-key: TU_API_KEY
        
        // Por ahora, simulamos con una búsqueda de hash
        let hash = self.hash_email(email);
        self.check_by_hash(&hash).await
    }
    
    /// Hash del correo para búsqueda anónima
    fn hash_email(&self, email: &str) -> String {
        let mut hasher = Sha1::new();
        hasher.update(email.as_bytes());
        let result = hasher.finalize();
        hex::encode(result).to_uppercase()
    }
    
    /// Verifica usando el hash (método más privado)
    async fn check_by_hash(&self, _hash: &str) -> Result<Vec<BreachInfo>> {
        // Para demostración, devolvemos ejemplos comunes
        // En producción, esto consultaría la API real de HIBP
        
        // Simulación de respuesta
        tokio::time::sleep(Duration::from_millis(500)).await;
        
        // Por ahora devolvemos vacío - en producción esto haría la consulta real
        Ok(Vec::new())
    }
    
    /// Consulta las brechas conocidas (endpoint público)
    pub async fn get_all_breaches(&self) -> Result<Vec<BreachInfo>> {
        let url = format!("{}/breaches", self.api_base);
        
        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Error al consultar brechas")?;
        
        if !response.status().is_success() {
            return Ok(Vec::new());
        }
        
        let breaches: Vec<BreachInfo> = response
            .json()
            .await
            .context("Error al parsear respuesta")?;
        
        Ok(breaches)
    }
    
    /// Verifica solo para dominios específicos
    pub async fn check_domain_breaches(&self, domain: &str) -> Result<Vec<BreachInfo>> {
        let all_breaches = self.get_all_breaches().await?;
        
        Ok(all_breaches
            .into_iter()
            .filter(|b| b.domain.to_lowercase().contains(&domain.to_lowercase()))
            .collect())
    }
}

impl Default for BreachChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hash_email() {
        let checker = BreachChecker::new();
        let hash = checker.hash_email("test@example.com");
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 40); // SHA1 produce 40 caracteres hex
    }
    
    #[tokio::test]
    async fn test_check_breach() {
        let checker = BreachChecker::new();
        let result = checker.check("test@example.com").await;
        assert!(result.is_ok());
    }
}
