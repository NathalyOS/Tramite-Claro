use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};
use trust_dns_resolver::TokioAsyncResolver;
use trust_dns_resolver::config::*;
use reqwest::Client;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MxRecord {
    pub exchange: String,
    pub preference: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainInfo {
    pub domain: String,
    pub has_mx: bool,
    pub mx_records: Vec<MxRecord>,
    pub txt_records: Vec<String>,
    pub is_disposable: bool,
    pub country: Option<String>,
    pub registrar: Option<String>,
}

pub struct DomainAnalyzer {
    resolver: TokioAsyncResolver,
    client: Client,
}

impl DomainAnalyzer {
    pub fn new() -> Self {
        let resolver = TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        );
        
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();
        
        Self { resolver, client }
    }
    
    /// Analiza un dominio completo desde un email
    pub async fn analyze(&self, email: &str) -> Result<DomainInfo> {
        let domain = email
            .split('@')
            .nth(1)
            .context("Email inválido")?;
        
        self.analyze_domain(domain).await
    }
    
    /// Analiza un dominio específico
    pub async fn analyze_domain(&self, domain: &str) -> Result<DomainInfo> {
        let mx_records = self.get_mx_records(domain).await?;
        let txt_records = self.get_txt_records(domain).await?;
        let is_disposable = self.check_disposable(domain).await;
        
        Ok(DomainInfo {
            domain: domain.to_string(),
            has_mx: !mx_records.is_empty(),
            mx_records,
            txt_records,
            is_disposable,
            country: None, // Se puede implementar con API de GeoIP
            registrar: None, // Se puede implementar con API de WHOIS
        })
    }
    
    /// Obtiene registros MX del dominio
    async fn get_mx_records(&self, domain: &str) -> Result<Vec<MxRecord>> {
        match self.resolver.mx_lookup(domain).await {
            Ok(lookup) => {
                let records = lookup
                    .iter()
                    .map(|mx| MxRecord {
                        exchange: mx.exchange().to_string().trim_end_matches('.').to_string(),
                        preference: mx.preference(),
                    })
                    .collect();
                Ok(records)
            }
            Err(_) => Ok(Vec::new()),
        }
    }
    
    /// Obtiene registros TXT del dominio
    async fn get_txt_records(&self, domain: &str) -> Result<Vec<String>> {
        match self.resolver.txt_lookup(domain).await {
            Ok(lookup) => {
                let records = lookup
                    .iter()
                    .flat_map(|txt| {
                        txt.iter()
                            .map(|data| String::from_utf8_lossy(data).to_string())
                    })
                    .collect();
                Ok(records)
            }
            Err(_) => Ok(Vec::new()),
        }
    }
    
    /// Verifica si es un dominio desechable/temporal
    async fn check_disposable(&self, domain: &str) -> bool {
        // Lista de dominios desechables conocidos
        let disposable_list = vec![
            "tempmail.com",
            "guerrillamail.com",
            "10minutemail.com",
            "mailinator.com",
            "throwaway.email",
            "temp-mail.org",
            "fakeinbox.com",
            "yopmail.com",
            "maildrop.cc",
            "trashmail.com",
            "getnada.com",
            "tempr.email",
            "disposablemail.com",
        ];
        
        disposable_list.iter().any(|d| domain.ends_with(d))
    }
    
    /// Verifica si el dominio tiene SPF configurado
    pub async fn check_spf(&self, domain: &str) -> Result<bool> {
        let txt_records = self.get_txt_records(domain).await?;
        
        Ok(txt_records.iter().any(|record| {
            record.to_lowercase().starts_with("v=spf1")
        }))
    }
    
    /// Verifica si el dominio tiene DMARC configurado
    pub async fn check_dmarc(&self, domain: &str) -> Result<bool> {
        let dmarc_domain = format!("_dmarc.{}", domain);
        let txt_records = self.get_txt_records(&dmarc_domain).await?;
        
        Ok(txt_records.iter().any(|record| {
            record.to_lowercase().starts_with("v=dmarc1")
        }))
    }
    
    /// Obtiene información WHOIS básica
    pub async fn get_whois_info(&self, domain: &str) -> Result<String> {
        // Nota: Para producción, se debería usar una API de WHOIS
        // o implementar el protocolo WHOIS directamente
        
        let url = format!("https://www.whois.com/whois/{}", domain);
        
        match self.client.get(&url).send().await {
            Ok(response) => {
                let text = response.text().await?;
                Ok(text)
            }
            Err(e) => Err(anyhow::anyhow!("Error obteniendo WHOIS: {}", e)),
        }
    }
}

impl Default for DomainAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_analyze_domain() {
        let analyzer = DomainAnalyzer::new();
        let result = analyzer.analyze_domain("gmail.com").await;
        assert!(result.is_ok());
        
        let info = result.unwrap();
        assert!(info.has_mx);
        assert!(!info.mx_records.is_empty());
    }
    
    #[tokio::test]
    async fn test_check_disposable() {
        let analyzer = DomainAnalyzer::new();
        assert!(analyzer.check_disposable("tempmail.com").await);
        assert!(!analyzer.check_disposable("gmail.com").await);
    }
    
    #[tokio::test]
    async fn test_check_spf() {
        let analyzer = DomainAnalyzer::new();
        let result = analyzer.check_spf("gmail.com").await;
        assert!(result.is_ok());
    }
}
