use regex::Regex;
use serde::{Deserialize, Serialize};
use anyhow::Result;
use lazy_static::lazy_static;

lazy_static! {
    static ref EMAIL_REGEX: Regex = Regex::new(
        r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$"
    ).unwrap();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub email: String,
    pub local_part: String,
    pub domain: String,
    pub is_disposable: bool,
    pub is_role_based: bool,
    pub errors: Vec<String>,
}

pub struct EmailValidator {
    disposable_domains: Vec<String>,
    role_accounts: Vec<String>,
}

impl EmailValidator {
    pub fn new() -> Self {
        Self {
            disposable_domains: vec![
                "tempmail.com".to_string(),
                "guerrillamail.com".to_string(),
                "10minutemail.com".to_string(),
                "mailinator.com".to_string(),
                "throwaway.email".to_string(),
                "temp-mail.org".to_string(),
                "fakeinbox.com".to_string(),
                "yopmail.com".to_string(),
                "maildrop.cc".to_string(),
            ],
            role_accounts: vec![
                "admin".to_string(),
                "support".to_string(),
                "info".to_string(),
                "noreply".to_string(),
                "no-reply".to_string(),
                "postmaster".to_string(),
                "webmaster".to_string(),
                "sales".to_string(),
                "contact".to_string(),
            ],
        }
    }
    
    pub fn validate(&self, email: &str) -> Result<ValidationResult> {
        let mut errors = Vec::new();
        let email = email.trim().to_lowercase();
        
        // Validación básica de formato
        if !EMAIL_REGEX.is_match(&email) {
            errors.push("Formato de correo inválido".to_string());
        }
        
        // Separar local y dominio
        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() != 2 {
            errors.push("Formato incorrecto: debe contener exactamente un @".to_string());
            return Ok(ValidationResult {
                is_valid: false,
                email: email.clone(),
                local_part: String::new(),
                domain: String::new(),
                is_disposable: false,
                is_role_based: false,
                errors,
            });
        }
        
        let local_part = parts[0].to_string();
        let domain = parts[1].to_string();
        
        // Validar longitud
        if local_part.len() > 64 {
            errors.push("Parte local demasiado larga (máx 64 caracteres)".to_string());
        }
        
        if domain.len() > 255 {
            errors.push("Dominio demasiado largo (máx 255 caracteres)".to_string());
        }
        
        // Detectar dominios desechables
        let is_disposable = self.disposable_domains.iter()
            .any(|d| domain.ends_with(d));
        
        // Detectar cuentas de rol
        let is_role_based = self.role_accounts.iter()
            .any(|r| local_part.starts_with(r));
        
        let is_valid = errors.is_empty();
        
        Ok(ValidationResult {
            is_valid,
            email,
            local_part,
            domain,
            is_disposable,
            is_role_based,
            errors,
        })
    }
    
    pub fn extract_domain(&self, email: &str) -> Option<String> {
        email.split('@').nth(1).map(|s| s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_valid_email() {
        let validator = EmailValidator::new();
        let result = validator.validate("test@example.com").unwrap();
        assert!(result.is_valid);
    }
    
    #[test]
    fn test_invalid_email() {
        let validator = EmailValidator::new();
        let result = validator.validate("invalid-email").unwrap();
        assert!(!result.is_valid);
    }
    
    #[test]
    fn test_disposable_email() {
        let validator = EmailValidator::new();
        let result = validator.validate("test@tempmail.com").unwrap();
        assert!(result.is_disposable);
    }
    
    #[test]
    fn test_role_based_email() {
        let validator = EmailValidator::new();
        let result = validator.validate("admin@example.com").unwrap();
        assert!(result.is_role_based);
    }
}
