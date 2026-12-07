use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};
use reqwest::Client;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedBreachInfo {
    pub email: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub hash: Option<String>,
    pub phone: Option<String>,
    pub name: Option<String>,
    pub address: Option<String>,
    pub ip_address: Option<String>,
    pub source: String,
    pub date_found: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailIntelligence {
    pub email: String,
    pub reputation_score: Option<i32>,
    pub suspicious: bool,
    pub references: i32,
    pub details: EmailDetails,
    pub credentials_leaked: bool,
    pub data_breach_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailDetails {
    pub blacklisted: bool,
    pub malicious_activity: bool,
    pub spam: bool,
    pub free_provider: bool,
    pub disposable: bool,
    pub deliverable: bool,
    pub accept_all: bool,
    pub valid_mx: bool,
    pub spoofable: bool,
    pub suspicious_tld: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneNumber {
    pub number: String,
    pub country: String,
    pub carrier: Option<String>,
    pub line_type: Option<String>,
}

pub struct AdvancedBreachChecker {
    client: Client,
    dehashed_api_key: Option<String>,
    emailrep_api_key: Option<String>,
    hunter_api_key: Option<String>,
}

impl AdvancedBreachChecker {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("EmailOSINT-Advanced/1.0 (Security Research)")
            .build()
            .unwrap();
        
        Self {
            client,
            dehashed_api_key: std::env::var("DEHASHED_API_KEY").ok(),
            emailrep_api_key: std::env::var("EMAILREP_API_KEY").ok(),
            hunter_api_key: std::env::var("HUNTER_API_KEY").ok(),
        }
    }
    
    /// Búsqueda completa en Dehashed (requiere API key)
    pub async fn search_dehashed(&self, email: &str) -> Result<Vec<AdvancedBreachInfo>> {
        if let Some(api_key) = &self.dehashed_api_key {
            let url = format!("https://api.dehashed.com/search?query=email:{}", email);
            
            let response = self.client
                .get(&url)
                .header("Accept", "application/json")
                .basic_auth("emailosint", Some(api_key))
                .send()
                .await?;
            
            if response.status().is_success() {
                #[derive(Deserialize)]
                struct DehashedResponse {
                    entries: Vec<DehashedEntry>,
                }
                
                #[derive(Deserialize)]
                struct DehashedEntry {
                    email: Option<String>,
                    username: Option<String>,
                    password: Option<String>,
                    hashed_password: Option<String>,
                    phone: Option<String>,
                    name: Option<String>,
                    address: Option<String>,
                    ip_address: Option<String>,
                    database_name: String,
                }
                
                let data: DehashedResponse = response.json().await?;
                
                return Ok(data.entries.iter().map(|e| AdvancedBreachInfo {
                    email: e.email.clone().unwrap_or_default(),
                    username: e.username.clone(),
                    password: e.password.clone(),
                    hash: e.hashed_password.clone(),
                    phone: e.phone.clone(),
                    name: e.name.clone(),
                    address: e.address.clone(),
                    ip_address: e.ip_address.clone(),
                    source: e.database_name.clone(),
                    date_found: chrono::Utc::now().to_rfc3339(),
                }).collect());
            }
        }
        
        Ok(Vec::new())
    }
    
    /// Análisis de reputación e inteligencia con EmailRep
    pub async fn get_email_intelligence(&self, email: &str) -> Result<EmailIntelligence> {
        let url = format!("https://emailrep.io/{}", email);
        
        let mut request = self.client.get(&url);
        
        if let Some(api_key) = &self.emailrep_api_key {
            request = request.header("Key", api_key);
        }
        
        let response = request.send().await?;
        
        if response.status().is_success() {
            #[derive(Deserialize)]
            struct EmailRepResponse {
                reputation: String,
                suspicious: bool,
                references: i32,
                details: EmailRepDetails,
                credentials_leaked: Option<bool>,
                data_breach: Option<bool>,
            }
            
            #[derive(Deserialize)]
            struct EmailRepDetails {
                blacklisted: bool,
                malicious_activity: bool,
                spam: bool,
                free_provider: bool,
                disposable: bool,
                deliverable: bool,
                accept_all: bool,
                valid_mx: bool,
                spoofable: bool,
                suspicious_tld: bool,
            }
            
            let data: EmailRepResponse = response.json().await?;
            
            let reputation_score = match data.reputation.as_str() {
                "high" => Some(90),
                "medium" => Some(50),
                "low" => Some(20),
                "none" => Some(0),
                _ => None,
            };
            
            return Ok(EmailIntelligence {
                email: email.to_string(),
                reputation_score,
                suspicious: data.suspicious,
                references: data.references,
                details: EmailDetails {
                    blacklisted: data.details.blacklisted,
                    malicious_activity: data.details.malicious_activity,
                    spam: data.details.spam,
                    free_provider: data.details.free_provider,
                    disposable: data.details.disposable,
                    deliverable: data.details.deliverable,
                    accept_all: data.details.accept_all,
                    valid_mx: data.details.valid_mx,
                    spoofable: data.details.spoofable,
                    suspicious_tld: data.details.suspicious_tld,
                },
                credentials_leaked: data.credentials_leaked.unwrap_or(false),
                data_breach_count: if data.data_breach.unwrap_or(false) { 1 } else { 0 },
            });
        }
        
        // Respuesta por defecto si no hay API key o falla
        Ok(EmailIntelligence {
            email: email.to_string(),
            reputation_score: None,
            suspicious: false,
            references: 0,
            details: EmailDetails {
                blacklisted: false,
                malicious_activity: false,
                spam: false,
                free_provider: email.contains("gmail.com") || email.contains("yahoo.com"),
                disposable: false,
                deliverable: true,
                accept_all: false,
                valid_mx: true,
                spoofable: false,
                suspicious_tld: false,
            },
            credentials_leaked: false,
            data_breach_count: 0,
        })
    }
    
    /// Búsqueda en LeakCheck (requiere API key)
    pub async fn search_leakcheck(&self, email: &str) -> Result<Vec<AdvancedBreachInfo>> {
        let api_key = std::env::var("LEAKCHECK_API_KEY").ok();
        
        if let Some(key) = api_key {
            let url = format!("https://leakcheck.io/api/public?check={}", email);
            
            let response = self.client
                .get(&url)
                .header("Authorization", format!("Bearer {}", key))
                .send()
                .await?;
            
            if response.status().is_success() {
                // Parsear respuesta de LeakCheck
                // Estructura similar a Dehashed
            }
        }
        
        Ok(Vec::new())
    }
    
    /// Búsqueda de información adicional con Hunter.io
    pub async fn search_hunter(&self, email: &str) -> Result<Option<HunterInfo>> {
        if let Some(api_key) = &self.hunter_api_key {
            let url = format!(
                "https://api.hunter.io/v2/email-verifier?email={}&api_key={}",
                email, api_key
            );
            
            let response = self.client.get(&url).send().await?;
            
            if response.status().is_success() {
                #[derive(Deserialize)]
                struct HunterResponse {
                    data: HunterData,
                }
                
                #[derive(Deserialize)]
                struct HunterData {
                    status: String,
                    result: String,
                    score: i32,
                    email: String,
                    regexp: bool,
                    gibberish: bool,
                    disposable: bool,
                    webmail: bool,
                    mx_records: bool,
                    smtp_server: bool,
                    smtp_check: bool,
                    accept_all: bool,
                    block: bool,
                }
                
                let data: HunterResponse = response.json().await?;
                
                return Ok(Some(HunterInfo {
                    email: data.data.email,
                    status: data.data.status,
                    score: data.data.score,
                    disposable: data.data.disposable,
                    webmail: data.data.webmail,
                    accept_all: data.data.accept_all,
                    blocked: data.data.block,
                }));
            }
        }
        
        Ok(None)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HunterInfo {
    pub email: String,
    pub status: String,
    pub score: i32,
    pub disposable: bool,
    pub webmail: bool,
    pub accept_all: bool,
    pub blocked: bool,
}

impl Default for AdvancedBreachChecker {
    fn default() -> Self {
        Self::new()
    }
}
