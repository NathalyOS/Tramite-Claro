use serde::{Deserialize, Serialize};
use anyhow::Result;
use chrono::Utc;

use crate::modules::{
    validator::ValidationResult,
    breach_checker::BreachInfo,
    domain_analyzer::DomainInfo,
    social_search::SocialProfile,
    reputation::ReputationScore,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct InvestigationReport {
    pub email: String,
    pub timestamp: String,
    pub validation: ValidationResult,
    pub breaches: Vec<BreachInfo>,
    pub domain_info: DomainInfo,
    pub social_profiles: Vec<SocialProfile>,
    pub reputation: ReputationScore,
    pub summary: ReportSummary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReportSummary {
    pub risk_assessment: String,
    pub total_breaches: usize,
    pub total_social_profiles: usize,
    pub reputation_score: u8,
    pub is_suspicious: bool,
    pub recommendations: Vec<String>,
}

pub struct ReportGenerator;

impl ReportGenerator {
    pub fn new() -> Self {
        Self
    }
    
    pub fn generate(
        &self,
        email: &str,
        validation: &ValidationResult,
        breaches: &[BreachInfo],
        domain_info: &DomainInfo,
        social_profiles: &[SocialProfile],
        reputation: &ReputationScore,
    ) -> Result<InvestigationReport> {
        let summary = self.generate_summary(
            breaches,
            social_profiles,
            reputation,
            domain_info,
        );
        
        Ok(InvestigationReport {
            email: email.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            validation: validation.clone(),
            breaches: breaches.to_vec(),
            domain_info: domain_info.clone(),
            social_profiles: social_profiles.to_vec(),
            reputation: reputation.clone(),
            summary,
        })
    }
    
    fn generate_summary(
        &self,
        breaches: &[BreachInfo],
        social_profiles: &[SocialProfile],
        reputation: &ReputationScore,
        domain_info: &DomainInfo,
    ) -> ReportSummary {
        let mut recommendations = Vec::new();
        
        // Evaluar si es sospechoso
        let is_suspicious = self.evaluate_suspicious(breaches, reputation, domain_info);
        
        // Generar recomendaciones
        if !breaches.is_empty() {
            recommendations.push(
                format!("⚠️ Este correo aparece en {} brechas de datos conocidas. Considerar como comprometido.", breaches.len())
            );
        }
        
        if reputation.score < 50 {
            recommendations.push(
                "⚠️ Score de reputación bajo. Verificar actividad sospechosa.".to_string()
            );
        }
        
        if domain_info.is_disposable {
            recommendations.push(
                "⚠️ Dominio desechable detectado. Alto riesgo de uso temporal o malicioso.".to_string()
            );
        }
        
        if !domain_info.has_mx {
            recommendations.push(
                "⚠️ No tiene registros MX válidos. Posible correo inválido o falso.".to_string()
            );
        }
        
        if reputation.domain_reputation.is_blacklisted {
            recommendations.push(
                format!(
                    "🚨 Dominio en {} blacklists. ALTO RIESGO.",
                    reputation.domain_reputation.blacklists.len()
                )
            );
        }
        
        if !reputation.domain_reputation.has_spf {
            recommendations.push(
                "ℹ️ No tiene SPF configurado. Vulnerable a spoofing.".to_string()
            );
        }
        
        if !reputation.domain_reputation.has_dmarc {
            recommendations.push(
                "ℹ️ No tiene DMARC configurado. Sin protección contra phishing.".to_string()
            );
        }
        
        if social_profiles.len() > 5 {
            recommendations.push(
                "ℹ️ Múltiples perfiles sociales encontrados. Posible usuario legítimo con presencia digital.".to_string()
            );
        }
        
        if recommendations.is_empty() {
            recommendations.push(
                "✅ No se detectaron indicadores significativos de riesgo.".to_string()
            );
        }
        
        ReportSummary {
            risk_assessment: reputation.risk_level.clone(),
            total_breaches: breaches.len(),
            total_social_profiles: social_profiles.len(),
            reputation_score: reputation.score,
            is_suspicious,
            recommendations,
        }
    }
    
    fn evaluate_suspicious(
        &self,
        breaches: &[BreachInfo],
        reputation: &ReputationScore,
        domain_info: &DomainInfo,
    ) -> bool {
        // Criterios para considerar sospechoso
        let many_breaches = breaches.len() > 3;
        let low_reputation = reputation.score < 40;
        let is_blacklisted = reputation.domain_reputation.is_blacklisted;
        let is_disposable = domain_info.is_disposable;
        let no_mx = !domain_info.has_mx;
        
        // Es sospechoso si cumple 2 o más criterios
        let suspicious_count = [
            many_breaches,
            low_reputation,
            is_blacklisted,
            is_disposable,
            no_mx,
        ]
        .iter()
        .filter(|&&x| x)
        .count();
        
        suspicious_count >= 2
    }
    
    pub fn generate_html(&self, report: &InvestigationReport) -> Result<String> {
        let html = format!(
            r#"<!DOCTYPE html>
<html lang="es">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Reporte OSINT - {email}</title>
    <style>
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            padding: 20px;
            color: #333;
        }}
        .container {{
            max-width: 1200px;
            margin: 0 auto;
            background: white;
            border-radius: 10px;
            box-shadow: 0 10px 40px rgba(0,0,0,0.3);
            overflow: hidden;
        }}
        .header {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 30px;
            text-align: center;
        }}
        .header h1 {{ font-size: 2.5em; margin-bottom: 10px; }}
        .header p {{ opacity: 0.9; }}
        .content {{ padding: 30px; }}
        .section {{
            margin-bottom: 30px;
            padding: 20px;
            background: #f8f9fa;
            border-radius: 8px;
            border-left: 4px solid #667eea;
        }}
        .section h2 {{
            color: #667eea;
            margin-bottom: 15px;
            font-size: 1.5em;
        }}
        .risk-badge {{
            display: inline-block;
            padding: 8px 16px;
            border-radius: 20px;
            font-weight: bold;
            font-size: 0.9em;
        }}
        .risk-low {{ background: #28a745; color: white; }}
        .risk-medium {{ background: #ffc107; color: #333; }}
        .risk-high {{ background: #dc3545; color: white; }}
        .info-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 15px;
            margin-top: 15px;
        }}
        .info-item {{
            padding: 15px;
            background: white;
            border-radius: 5px;
            border: 1px solid #ddd;
        }}
        .info-item strong {{
            color: #667eea;
            display: block;
            margin-bottom: 5px;
        }}
        .breach-item {{
            background: white;
            padding: 15px;
            margin: 10px 0;
            border-radius: 5px;
            border-left: 3px solid #dc3545;
        }}
        .social-link {{
            display: inline-block;
            margin: 5px 10px 5px 0;
            padding: 8px 15px;
            background: #667eea;
            color: white;
            text-decoration: none;
            border-radius: 5px;
            transition: background 0.3s;
        }}
        .social-link:hover {{ background: #764ba2; }}
        .recommendation {{
            padding: 10px 15px;
            margin: 8px 0;
            background: white;
            border-radius: 5px;
            border-left: 3px solid #ffc107;
        }}
        .footer {{
            text-align: center;
            padding: 20px;
            background: #f8f9fa;
            color: #666;
            font-size: 0.9em;
        }}
        .score-circle {{
            width: 100px;
            height: 100px;
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 2em;
            font-weight: bold;
            margin: 20px auto;
        }}
        .score-low {{ background: #dc3545; color: white; }}
        .score-medium {{ background: #ffc107; color: #333; }}
        .score-high {{ background: #28a745; color: white; }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>📧 Reporte de Investigación OSINT</h1>
            <p>Email: <strong>{email}</strong></p>
            <p>Fecha: {timestamp}</p>
        </div>
        
        <div class="content">
            <!-- Resumen Ejecutivo -->
            <div class="section">
                <h2>🎯 Resumen Ejecutivo</h2>
                <div class="info-grid">
                    <div class="info-item">
                        <strong>Nivel de Riesgo</strong>
                        <span class="risk-badge risk-{risk_level}">{risk_level_text}</span>
                    </div>
                    <div class="info-item">
                        <strong>Score de Reputación</strong>
                        <div class="score-circle score-{score_class}">{reputation_score}</div>
                    </div>
                    <div class="info-item">
                        <strong>Brechas Detectadas</strong>
                        <div style="font-size: 2em; color: #dc3545;">{total_breaches}</div>
                    </div>
                    <div class="info-item">
                        <strong>Perfiles Sociales</strong>
                        <div style="font-size: 2em; color: #667eea;">{total_profiles}</div>
                    </div>
                </div>
            </div>
            
            <!-- Recomendaciones -->
            <div class="section">
                <h2>⚠️ Recomendaciones</h2>
                {recommendations_html}
            </div>
            
            <!-- Información del Dominio -->
            <div class="section">
                <h2>🌐 Análisis del Dominio</h2>
                <div class="info-grid">
                    <div class="info-item">
                        <strong>Dominio</strong>
                        {domain}
                    </div>
                    <div class="info-item">
                        <strong>Registros MX</strong>
                        {mx_count} registros
                    </div>
                    <div class="info-item">
                        <strong>¿Es Desechable?</strong>
                        {is_disposable}
                    </div>
                    <div class="info-item">
                        <strong>¿En Blacklist?</strong>
                        {is_blacklisted}
                    </div>
                </div>
            </div>
            
            <!-- Brechas de Datos -->
            {breaches_html}
            
            <!-- Perfiles Sociales -->
            {social_html}
        </div>
        
        <div class="footer">
            <p><strong>EmailOSINT v0.1.0</strong> - Herramienta OSINT Ética</p>
            <p>Este reporte es confidencial y solo debe ser usado para fines de seguridad autorizados</p>
        </div>
    </div>
</body>
</html>"#,
            email = report.email,
            timestamp = report.timestamp,
            risk_level = report.summary.risk_assessment,
            risk_level_text = report.summary.risk_assessment.to_uppercase(),
            reputation_score = report.summary.reputation_score,
            score_class = if report.summary.reputation_score > 70 { "high" } else if report.summary.reputation_score > 40 { "medium" } else { "low" },
            total_breaches = report.summary.total_breaches,
            total_profiles = report.summary.total_social_profiles,
            recommendations_html = self.format_recommendations(&report.summary.recommendations),
            domain = report.domain_info.domain,
            mx_count = report.domain_info.mx_records.len(),
            is_disposable = if report.domain_info.is_disposable { "⚠️ Sí" } else { "✅ No" },
            is_blacklisted = if report.reputation.domain_reputation.is_blacklisted { 
                format!("🚨 Sí ({} listas)", report.reputation.domain_reputation.blacklists.len())
            } else { 
                "✅ No".to_string() 
            },
            breaches_html = self.format_breaches(&report.breaches),
            social_html = self.format_social_profiles(&report.social_profiles),
        );
        
        Ok(html)
    }
    
    fn format_recommendations(&self, recommendations: &[String]) -> String {
        recommendations
            .iter()
            .map(|r| format!("<div class=\"recommendation\">{}</div>", r))
            .collect::<Vec<_>>()
            .join("\n")
    }
    
    fn format_breaches(&self, breaches: &[BreachInfo]) -> String {
        if breaches.is_empty() {
            return String::from(
                "<div class=\"section\"><h2>🔓 Brechas de Datos</h2><p>✅ No se encontraron brechas conocidas</p></div>"
            );
        }
        
        let breaches_html = breaches
            .iter()
            .map(|b| {
                format!(
                    "<div class=\"breach-item\">
                        <strong style=\"color: #dc3545;\">{}</strong><br>
                        <small>Fecha: {} | Cuentas afectadas: {}</small><br>
                        Datos comprometidos: {}
                    </div>",
                    b.name,
                    b.breach_date,
                    b.pwn_count,
                    b.data_classes.join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        
        format!(
            "<div class=\"section\"><h2>🔓 Brechas de Datos ({} encontradas)</h2>{}</div>",
            breaches.len(),
            breaches_html
        )
    }
    
    fn format_social_profiles(&self, profiles: &[SocialProfile]) -> String {
        if profiles.is_empty() {
            return String::from(
                "<div class=\"section\"><h2>👤 Perfiles Sociales</h2><p>ℹ️ No se encontraron perfiles públicos</p></div>"
            );
        }
        
        let profiles_html = profiles
            .iter()
            .map(|p| {
                format!(
                    "<a href=\"{}\" class=\"social-link\" target=\"_blank\">{}</a>",
                    p.url, p.platform
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        
        format!(
            "<div class=\"section\"><h2>👤 Perfiles Sociales ({} encontrados)</h2>{}</div>",
            profiles.len(),
            profiles_html
        )
    }
}

impl Default for ReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}
