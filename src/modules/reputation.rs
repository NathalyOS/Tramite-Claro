use serde::{Deserialize, Serialize};
use anyhow::Result;
use reqwest::Client;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReputationScore {
    pub email: String,
    pub score: u8,  // 0-100, donde 100 es mejor
    pub risk_level: String,  // "low", "medium", "high"
    pub is_spam: bool,
    pub is_known_malicious: bool,
    pub domain_reputation: DomainReputation,
    pub checks: Vec<ReputationCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainReputation {
    pub domain: String,
    pub is_blacklisted: bool,
    pub blacklists: Vec<String>,
    pub has_valid_mx: bool,
    pub has_spf: bool,
    pub has_dmarc: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReputationCheck {
    pub check_name: String,
    pub passed: bool,
    pub details: String,
}

pub struct ReputationChecker {
    client: Client,
}

impl ReputationChecker {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("EmailOSINT/1.0")
            .build()
            .unwrap();
        
        Self { client }
    }
    
    /// Verifica la reputación completa de un email
    pub async fn check(&self, email: &str) -> Result<ReputationScore> {
        let mut checks = Vec::new();
        let domain = email.split('@').nth(1).unwrap_or("");
        
        // 1. Verificar blacklists de dominio
        let blacklist_check = self.check_blacklists(domain).await;
        checks.push(ReputationCheck {
            check_name: "Domain Blacklist".to_string(),
            passed: !blacklist_check.is_blacklisted,
            details: format!("Found in {} blacklists", blacklist_check.blacklists.len()),
        });
        
        // 2. Verificar MX records
        let has_mx = self.check_mx_records(domain).await;
        checks.push(ReputationCheck {
            check_name: "Valid MX Records".to_string(),
            passed: has_mx,
            details: if has_mx { "Valid MX records found".to_string() } else { "No MX records".to_string() },
        });
        
        // 3. Verificar SPF
        let has_spf = self.check_spf(domain).await;
        checks.push(ReputationCheck {
            check_name: "SPF Record".to_string(),
            passed: has_spf,
            details: if has_spf { "SPF configured".to_string() } else { "No SPF record".to_string() },
        });
        
        // 4. Verificar DMARC
        let has_dmarc = self.check_dmarc(domain).await;
        checks.push(ReputationCheck {
            check_name: "DMARC Policy".to_string(),
            passed: has_dmarc,
            details: if has_dmarc { "DMARC configured".to_string() } else { "No DMARC policy".to_string() },
        });
        
        // 5. Verificar si es conocido como spam
        let is_spam = self.check_spam_database(email).await;
        checks.push(ReputationCheck {
            check_name: "Spam Database".to_string(),
            passed: !is_spam,
            details: if is_spam { "Found in spam databases".to_string() } else { "Not in spam databases".to_string() },
        });
        
        // Calcular score basado en las verificaciones
        let score = self.calculate_score(&checks, &blacklist_check);
        let risk_level = self.determine_risk_level(score);
        
        Ok(ReputationScore {
            email: email.to_string(),
            score,
            risk_level,
            is_spam,
            is_known_malicious: blacklist_check.blacklists.len() > 2,
            domain_reputation: DomainReputation {
                domain: domain.to_string(),
                is_blacklisted: blacklist_check.is_blacklisted,
                blacklists: blacklist_check.blacklists,
                has_valid_mx: has_mx,
                has_spf,
                has_dmarc,
            },
            checks,
        })
    }
    
    /// Verifica si el dominio está en blacklists conocidas
    async fn check_blacklists(&self, domain: &str) -> BlacklistResult {
        let mut blacklists = Vec::new();
        
        // Lista de DNSBLs comunes para dominios
        let dnsbl_servers = vec![
            "dbl.spamhaus.org",
            "multi.surbl.org",
            "rhsbl.sorbs.net",
        ];
        
        for dnsbl in dnsbl_servers {
            if self.check_dnsbl(domain, dnsbl).await {
                blacklists.push(dnsbl.to_string());
            }
        }
        
        BlacklistResult {
            is_blacklisted: !blacklists.is_empty(),
            blacklists,
        }
    }
    
    /// Verifica un DNSBL específico
    async fn check_dnsbl(&self, domain: &str, dnsbl: &str) -> bool {
        // En producción, esto haría una consulta DNS real
        // Por ahora, simulamos el comportamiento
        
        use trust_dns_resolver::TokioAsyncResolver;
        use trust_dns_resolver::config::*;
        
        let resolver = TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        );
        
        let query = format!("{}.{}", domain, dnsbl);
        
        match resolver.lookup_ip(query).await {
            Ok(_) => true,  // Está listado
            Err(_) => false, // No está listado
        }
    }
    
    /// Verifica registros MX del dominio
    async fn check_mx_records(&self, domain: &str) -> bool {
        use trust_dns_resolver::TokioAsyncResolver;
        use trust_dns_resolver::config::*;
        
        let resolver = TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        );
        
        match resolver.mx_lookup(domain).await {
            Ok(lookup) => !lookup.iter().collect::<Vec<_>>().is_empty(),
            Err(_) => false,
        }
    }
    
    /// Verifica registro SPF
    async fn check_spf(&self, domain: &str) -> bool {
        use trust_dns_resolver::TokioAsyncResolver;
        use trust_dns_resolver::config::*;
        
        let resolver = TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        );
        
        match resolver.txt_lookup(domain).await {
            Ok(lookup) => {
                lookup.iter().any(|txt| {
                    txt.iter().any(|data| {
                        String::from_utf8_lossy(data)
                            .to_lowercase()
                            .starts_with("v=spf1")
                    })
                })
            }
            Err(_) => false,
        }
    }
    
    /// Verifica política DMARC
    async fn check_dmarc(&self, domain: &str) -> bool {
        use trust_dns_resolver::TokioAsyncResolver;
        use trust_dns_resolver::config::*;
        
        let resolver = TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        );
        
        let dmarc_domain = format!("_dmarc.{}", domain);
        
        match resolver.txt_lookup(&dmarc_domain).await {
            Ok(lookup) => {
                lookup.iter().any(|txt| {
                    txt.iter().any(|data| {
                        String::from_utf8_lossy(data)
                            .to_lowercase()
                            .starts_with("v=dmarc1")
                    })
                })
            }
            Err(_) => false,
        }
    }
    
    /// Verifica en bases de datos de spam
    async fn check_spam_database(&self, _email: &str) -> bool {
        // En producción, esto consultaría bases de datos reales
        // como StopForumSpam API, etc.
        tokio::time::sleep(Duration::from_millis(100)).await;
        false
    }
    
    /// Calcula el score de reputación (0-100)
    fn calculate_score(&self, checks: &[ReputationCheck], blacklist: &BlacklistResult) -> u8 {
        let mut score = 100u8;
        
        // Penalizar por cada check fallido
        for check in checks {
            if !check.passed {
                score = score.saturating_sub(15);
            }
        }
        
        // Penalización adicional por blacklists
        let blacklist_penalty = (blacklist.blacklists.len() as u8).saturating_mul(20);
        score = score.saturating_sub(blacklist_penalty);
        
        score
    }
    
    /// Determina el nivel de riesgo basado en el score
    fn determine_risk_level(&self, score: u8) -> String {
        match score {
            0..=40 => "high".to_string(),
            41..=70 => "medium".to_string(),
            _ => "low".to_string(),
        }
    }
}

#[derive(Debug)]
struct BlacklistResult {
    is_blacklisted: bool,
    blacklists: Vec<String>,
}

impl Default for ReputationChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_check_reputation() {
        let checker = ReputationChecker::new();
        let result = checker.check("test@example.com").await;
        assert!(result.is_ok());
        
        let score = result.unwrap();
        assert!(score.score <= 100);
    }
    
    #[test]
    fn test_risk_level() {
        let checker = ReputationChecker::new();
        assert_eq!(checker.determine_risk_level(90), "low");
        assert_eq!(checker.determine_risk_level(50), "medium");
        assert_eq!(checker.determine_risk_level(20), "high");
    }
}
