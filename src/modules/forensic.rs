use serde::{Deserialize, Serialize};
use anyhow::Result;
use colored::*;

use super::advanced_breach::{AdvancedBreachChecker, EmailIntelligence, AdvancedBreachInfo};
use super::pattern_search::{PatternSearcher, PatternMatch};
use super::domain_analyzer::DomainAnalyzer;
use super::reputation::ReputationChecker;

#[derive(Debug, Serialize, Deserialize)]
pub struct ForensicReport {
    pub email: String,
    pub timestamp: String,
    pub investigation_summary: InvestigationSummary,
    pub email_intelligence: Option<EmailIntelligence>,
    pub advanced_breaches: Vec<AdvancedBreachInfo>,
    pub pattern_matches: Vec<PatternMatch>,
    pub phone_numbers: Vec<String>,
    pub associated_names: Vec<String>,
    pub associated_usernames: Vec<String>,
    pub ip_addresses: Vec<String>,
    pub creation_estimate: Option<String>,
    pub risk_assessment: RiskAssessment,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InvestigationSummary {
    pub total_data_points: usize,
    pub confidence_level: String,
    pub actionable_leads: Vec<String>,
    pub recommended_actions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub threat_level: String,
    pub is_compromised: bool,
    pub is_malicious: bool,
    pub indicators: Vec<String>,
}

pub struct ForensicInvestigator {
    advanced_checker: AdvancedBreachChecker,
    pattern_searcher: PatternSearcher,
    domain_analyzer: DomainAnalyzer,
    reputation_checker: ReputationChecker,
}

impl ForensicInvestigator {
    pub fn new() -> Self {
        Self {
            advanced_checker: AdvancedBreachChecker::new(),
            pattern_searcher: PatternSearcher::new(),
            domain_analyzer: DomainAnalyzer::new(),
            reputation_checker: ReputationChecker::new(),
        }
    }
    
    /// Investigación forense completa
    pub async fn investigate(&self, email: &str) -> Result<ForensicReport> {
        println!("\n{}", "🔬 INICIANDO INVESTIGACIÓN FORENSE AVANZADA".cyan().bold());
        println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
        
        // 1. Búsqueda en bases de datos de brechas avanzadas
        println!("\n{}", "🔓 Buscando en bases de datos de brechas avanzadas...".yellow());
        let dehashed_results = self.advanced_checker.search_dehashed(email).await
            .unwrap_or_default();
        let leakcheck_results = self.advanced_checker.search_leakcheck(email).await
            .unwrap_or_default();
        
        let mut all_breaches = dehashed_results;
        all_breaches.extend(leakcheck_results);
        
        if !all_breaches.is_empty() {
            println!("   ⚠️  {} resultados en bases de brechas", all_breaches.len().to_string().red().bold());
        } else {
            println!("   ✅ No se encontraron brechas en bases avanzadas");
        }
        
        // 2. Inteligencia de email
        println!("\n{}", "🧠 Obteniendo inteligencia de email...".yellow());
        let intelligence = self.advanced_checker.get_email_intelligence(email).await.ok();
        
        if let Some(ref intel) = intelligence {
            println!("   Referencias: {}", intel.references);
            println!("   Sospechoso: {}", if intel.suspicious { "SÍ ⚠️".red() } else { "NO ✅".green() });
            if intel.credentials_leaked {
                println!("   {} Credenciales filtradas detectadas", "🚨".red());
            }
        }
        
        // 3. Búsqueda de patrones en la web
        println!("\n{}", "🔍 Buscando patrones del username en toda la web...".yellow());
        let username = self.pattern_searcher.extract_username(email);
        println!("   Username extraído: {}", username.cyan());
        
        let pattern_matches = self.pattern_searcher.search_pattern(email).await
            .unwrap_or_default();
        
        if !pattern_matches.is_empty() {
            println!("   ✅ {} plataformas encontradas:", pattern_matches.len());
            for m in &pattern_matches {
                println!("      • {}: {}", m.platform.green(), m.url);
                if let Some(ref context) = m.context {
                    println!("        └─ {}", context.dimmed());
                }
            }
        } else {
            println!("   ℹ️  No se encontraron perfiles públicos con este username");
        }
        
        // 4. Extraer información de brechas
        let mut phone_numbers: Vec<String> = Vec::new();
        let mut associated_names: Vec<String> = Vec::new();
        let mut associated_usernames: Vec<String> = Vec::new();
        let mut ip_addresses: Vec<String> = Vec::new();
        
        for breach in &all_breaches {
            if let Some(ref phone) = breach.phone {
                if !phone_numbers.contains(phone) {
                    phone_numbers.push(phone.clone());
                }
            }
            if let Some(ref name) = breach.name {
                if !associated_names.contains(name) {
                    associated_names.push(name.clone());
                }
            }
            if let Some(ref username) = breach.username {
                if !associated_usernames.contains(username) {
                    associated_usernames.push(username.clone());
                }
            }
            if let Some(ref ip) = breach.ip_address {
                if !ip_addresses.contains(ip) {
                    ip_addresses.push(ip.clone());
                }
            }
        }
        
        // 5. Mostrar hallazgos críticos
        if !phone_numbers.is_empty() || !associated_names.is_empty() {
            println!("\n{}", "🎯 INFORMACIÓN CRÍTICA ENCONTRADA:".green().bold());
            
            if !phone_numbers.is_empty() {
                println!("\n   📱 NÚMEROS DE TELÉFONO:");
                for phone in &phone_numbers {
                    println!("      • {}", phone.cyan().bold());
                }
            }
            
            if !associated_names.is_empty() {
                println!("\n   👤 NOMBRES ASOCIADOS:");
                for name in &associated_names {
                    println!("      • {}", name.cyan().bold());
                }
            }
            
            if !associated_usernames.is_empty() {
                println!("\n   🏷️  USERNAMES ALTERNATIVOS:");
                for username in &associated_usernames {
                    println!("      • {}", username.cyan());
                }
            }
            
            if !ip_addresses.is_empty() {
                println!("\n   🌐 DIRECCIONES IP:");
                for ip in &ip_addresses {
                    println!("      • {}", ip.cyan());
                }
            }
        }
        
        // 6. Análisis de reputación
        println!("\n{}", "⚖️  Analizando reputación y amenazas...".yellow());
        let reputation = self.reputation_checker.check(email).await?;
        
        // 7. Generar evaluación de riesgo
        let risk_assessment = self.assess_risk(
            &all_breaches,
            &intelligence,
            &reputation,
        );
        
        println!("\n{}", "📊 EVALUACIÓN DE RIESGO:".yellow().bold());
        println!("   Nivel de amenaza: {}", 
            match risk_assessment.threat_level.as_str() {
                "CRÍTICO" => risk_assessment.threat_level.red().bold(),
                "ALTO" => risk_assessment.threat_level.red(),
                "MEDIO" => risk_assessment.threat_level.yellow(),
                _ => risk_assessment.threat_level.green(),
            }
        );
        
        if risk_assessment.is_compromised {
            println!("   {} Cuenta COMPROMETIDA", "🚨".red());
        }
        
        if risk_assessment.is_malicious {
            println!("   {} Actividad MALICIOSA detectada", "⚠️".red());
        }
        
        // 8. Generar leads accionables
        let actionable_leads = self.generate_leads(
            &all_breaches,
            &pattern_matches,
            &phone_numbers,
            &associated_names,
        );
        
        if !actionable_leads.is_empty() {
            println!("\n{}", "💡 LEADS ACCIONABLES:".green().bold());
            for (i, lead) in actionable_leads.iter().enumerate() {
                println!("   {}. {}", i + 1, lead);
            }
        }
        
        // 9. Recomendaciones
        let recommendations = self.generate_recommendations(&risk_assessment);
        
        println!("\n{}", "📋 ACCIONES RECOMENDADAS:".cyan().bold());
        for (i, rec) in recommendations.iter().enumerate() {
            println!("   {}. {}", i + 1, rec);
        }
        
        // Construir reporte
        let total_data_points = all_breaches.len() + pattern_matches.len() + 
                               phone_numbers.len() + associated_names.len();
        
        let confidence_level = if total_data_points > 10 {
            "ALTA"
        } else if total_data_points > 5 {
            "MEDIA"
        } else {
            "BAJA"
        }.to_string();
        
        Ok(ForensicReport {
            email: email.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            investigation_summary: InvestigationSummary {
                total_data_points,
                confidence_level,
                actionable_leads,
                recommended_actions: recommendations,
            },
            email_intelligence: intelligence,
            advanced_breaches: all_breaches,
            pattern_matches,
            phone_numbers,
            associated_names,
            associated_usernames,
            ip_addresses,
            creation_estimate: None,
            risk_assessment,
        })
    }
    
    fn assess_risk(
        &self,
        breaches: &[AdvancedBreachInfo],
        intelligence: &Option<EmailIntelligence>,
        reputation: &super::reputation::ReputationScore,
    ) -> RiskAssessment {
        let mut indicators = Vec::new();
        let mut is_compromised = false;
        let mut is_malicious = false;
        
        // Evaluar brechas
        if !breaches.is_empty() {
            is_compromised = true;
            indicators.push(format!("Encontrado en {} brechas de datos", breaches.len()));
            
            // Verificar si hay contraseñas expuestas
            let passwords_found = breaches.iter()
                .filter(|b| b.password.is_some() || b.hash.is_some())
                .count();
            
            if passwords_found > 0 {
                indicators.push(format!("{} contraseñas/hashes expuestos", passwords_found));
            }
        }
        
        // Evaluar inteligencia
        if let Some(intel) = intelligence {
            if intel.suspicious {
                is_malicious = true;
                indicators.push("Marcado como sospechoso en EmailRep".to_string());
            }
            
            if intel.details.malicious_activity {
                is_malicious = true;
                indicators.push("Actividad maliciosa detectada".to_string());
            }
            
            if intel.details.spam {
                indicators.push("Asociado con spam".to_string());
            }
            
            if intel.credentials_leaked {
                is_compromised = true;
                indicators.push("Credenciales filtradas confirmadas".to_string());
            }
        }
        
        // Evaluar reputación
        if reputation.score < 40 {
            is_malicious = true;
            indicators.push(format!("Score de reputación muy bajo: {}", reputation.score));
        }
        
        if reputation.domain_reputation.is_blacklisted {
            is_malicious = true;
            indicators.push("Dominio en blacklists".to_string());
        }
        
        // Determinar nivel de amenaza
        let threat_level = if is_malicious && is_compromised {
            "CRÍTICO"
        } else if is_malicious {
            "ALTO"
        } else if is_compromised {
            "MEDIO"
        } else {
            "BAJO"
        }.to_string();
        
        RiskAssessment {
            threat_level,
            is_compromised,
            is_malicious,
            indicators,
        }
    }
    
    fn generate_leads(
        &self,
        breaches: &[AdvancedBreachInfo],
        patterns: &[PatternMatch],
        phones: &[String],
        names: &[String],
    ) -> Vec<String> {
        let mut leads = Vec::new();
        
        if !phones.is_empty() {
            leads.push(format!(
                "Investigar números de teléfono encontrados: {}",
                phones.join(", ")
            ));
        }
        
        if !names.is_empty() {
            leads.push(format!(
                "Verificar identidades: {}",
                names.join(", ")
            ));
        }
        
        if !patterns.is_empty() {
            let platforms: Vec<String> = patterns.iter()
                .map(|p| p.platform.clone())
                .collect();
            leads.push(format!(
                "Revisar perfiles en: {}",
                platforms.join(", ")
            ));
        }
        
        if !breaches.is_empty() {
            let sources: Vec<String> = breaches.iter()
                .take(3)
                .map(|b| b.source.clone())
                .collect();
            leads.push(format!(
                "Analizar brechas específicas: {}",
                sources.join(", ")
            ));
        }
        
        leads
    }
    
    fn generate_recommendations(&self, risk: &RiskAssessment) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        match risk.threat_level.as_str() {
            "CRÍTICO" | "ALTO" => {
                recommendations.push("🚨 ACCIÓN INMEDIATA: Bloquear este correo del reenvío".to_string());
                recommendations.push("Cambiar contraseñas de TODAS las cuentas comprometidas".to_string());
                recommendations.push("Activar autenticación de dos factores (2FA)".to_string());
                recommendations.push("Contactar a Google con orden judicial para más datos".to_string());
                recommendations.push("Presentar denuncia formal ante autoridades".to_string());
            }
            "MEDIO" => {
                recommendations.push("⚠️ Monitorear actividad del correo".to_string());
                recommendations.push("Verificar logs de acceso a la cuenta comprometida".to_string());
                recommendations.push("Considerar contactar a Google/autoridades".to_string());
            }
            _ => {
                recommendations.push("✅ Mantener vigilancia rutinaria".to_string());
                recommendations.push("Documentar hallazgos para referencia futura".to_string());
            }
        }
        
        recommendations.push("Revisar todos los leads accionables listados arriba".to_string());
        recommendations.push("Guardar este reporte como evidencia".to_string());
        
        recommendations
    }
}

impl Default for ForensicInvestigator {
    fn default() -> Self {
        Self::new()
    }
}
