use clap::{Parser, Subcommand};
use colored::*;
use anyhow::Result;
use tracing::{info, error};
use tracing_subscriber::{fmt, EnvFilter};

mod modules;
mod utils;

use modules::{
    validator::EmailValidator,
    breach_checker::BreachChecker,
    domain_analyzer::DomainAnalyzer,
    social_search::SocialSearcher,
    reputation::ReputationChecker,
    forensic::ForensicInvestigator,
};
use utils::{report::ReportGenerator, logger::AuditLogger};

#[derive(Parser)]
#[command(author, version, about = "EmailOSINT - Herramienta OSINT ética para investigación de correos maliciosos", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analiza un correo electrónico individual
    Scan {
        /// Correo electrónico a investigar
        #[arg(short, long)]
        email: String,
        
        /// Generar reporte HTML
        #[arg(long, default_value = "false")]
        html: bool,
        
        /// Archivo de salida para el reporte
        #[arg(short, long, default_value = "report.json")]
        output: String,
    },
    
    /// Analiza múltiples correos desde un archivo
    Batch {
        /// Archivo con lista de correos (uno por línea)
        #[arg(short, long)]
        file: String,
        
        /// Directorio de salida para reportes
        #[arg(short, long, default_value = "reports")]
        output: String,
    },
    
    /// Verifica solo si un correo aparece en brechas de datos
    CheckBreach {
        /// Correo electrónico a verificar
        #[arg(short, long)]
        email: String,
    },
    
    /// Analiza la reputación de un dominio
    CheckDomain {
        /// Dominio a analizar
        #[arg(short, long)]
        domain: String,
    },
    
    /// Investigación forense avanzada (APIs de pago requeridas)
    Forensic {
        /// Correo electrónico a investigar
        #[arg(short, long)]
        email: String,
        
        /// Archivo de salida para el reporte
        #[arg(short, long, default_value = "forensic_report.json")]
        output: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Inicializar sistema de logs
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env()
            .add_directive(tracing::Level::INFO.into()))
        .init();
    
    // Banner
    print_banner();
    print_disclaimer();
    
    let cli = Cli::parse();
    let audit_logger = AuditLogger::new()?;
    
    match cli.command {
        Commands::Scan { email, html, output } => {
            info!("Iniciando análisis de: {}", email);
            audit_logger.log_scan(&email, "single_scan").await?;
            
            scan_email(&email, html, &output).await?;
        }
        
        Commands::Batch { file, output } => {
            info!("Iniciando análisis batch desde: {}", file);
            audit_logger.log_scan(&file, "batch_scan").await?;
            
            scan_batch(&file, &output).await?;
        }
        
        Commands::CheckBreach { email } => {
            info!("Verificando brechas para: {}", email);
            audit_logger.log_scan(&email, "breach_check").await?;
            
            check_breach(&email).await?;
        }
        
        Commands::CheckDomain { domain } => {
            info!("Analizando dominio: {}", domain);
            audit_logger.log_scan(&domain, "domain_check").await?;
            
            check_domain(&domain).await?;
        }
        
        Commands::Forensic { email, output } => {
            info!("Iniciando investigación forense de: {}", email);
            audit_logger.log_scan(&email, "forensic_investigation").await?;
            
            forensic_investigation(&email, &output).await?;
        }
    }
    
    Ok(())
}

async fn scan_email(email: &str, generate_html: bool, output: &str) -> Result<()> {
    println!("\n{}", "🔍 Iniciando análisis completo...".cyan().bold());
    
    // 1. Validación
    println!("\n{}", "📧 Validando formato de correo...".yellow());
    let validator = EmailValidator::new();
    let validation = validator.validate(email)?;
    
    if !validation.is_valid {
        error!("❌ Correo inválido: {:?}", validation.errors);
        return Ok(());
    }
    println!("✅ Formato válido");
    
    // 2. Verificar brechas
    println!("\n{}", "🔓 Verificando brechas de datos...".yellow());
    let breach_checker = BreachChecker::new();
    let breaches = breach_checker.check(email).await?;
    
    if breaches.is_empty() {
        println!("✅ No se encontraron brechas conocidas");
    } else {
        println!("⚠️  {} brechas encontradas:", breaches.len());
        for breach in &breaches {
            println!("   • {} ({})", breach.name.red(), breach.breach_date);
        }
    }
    
    // 3. Análisis de dominio
    println!("\n{}", "🌐 Analizando dominio...".yellow());
    let domain_analyzer = DomainAnalyzer::new();
    let domain_info = domain_analyzer.analyze(email).await?;
    println!("✅ Dominio: {} | País: {:?}", domain_info.domain, domain_info.country);
    println!("   Registros MX: {}", domain_info.mx_records.len());
    
    // 4. Búsqueda en redes sociales
    println!("\n{}", "👤 Buscando presencia en redes sociales...".yellow());
    let social_searcher = SocialSearcher::new();
    let social_profiles = social_searcher.search(email).await?;
    
    if social_profiles.is_empty() {
        println!("ℹ️  No se encontraron perfiles públicos");
    } else {
        println!("✅ {} perfiles encontrados:", social_profiles.len());
        for profile in &social_profiles {
            println!("   • {}: {}", profile.platform.green(), profile.url);
        }
    }
    
    // 5. Reputación
    println!("\n{}", "⚖️  Verificando reputación...".yellow());
    let reputation_checker = ReputationChecker::new();
    let reputation = reputation_checker.check(email).await?;
    
    let status_color = match reputation.risk_level.as_str() {
        "high" => "ALTO".red(),
        "medium" => "MEDIO".yellow(),
        _ => "BAJO".green(),
    };
    println!("Risk level: {}", status_color);
    println!("Score: {}/100", reputation.score);
    
    // 6. Generar reporte
    println!("\n{}", "📄 Generando reporte...".yellow());
    let report_gen = ReportGenerator::new();
    let report = report_gen.generate(
        email,
        &validation,
        &breaches,
        &domain_info,
        &social_profiles,
        &reputation,
    )?;
    
    // Guardar reporte JSON
    std::fs::write(output, serde_json::to_string_pretty(&report)?)?;
    println!("✅ Reporte JSON guardado: {}", output.green());
    
    // Generar HTML si se solicita
    if generate_html {
        let html_output = output.replace(".json", ".html");
        let html_content = report_gen.generate_html(&report)?;
        std::fs::write(&html_output, html_content)?;
        println!("✅ Reporte HTML guardado: {}", html_output.green());
    }
    
    println!("\n{}", "✨ Análisis completado".green().bold());
    
    Ok(())
}

async fn scan_batch(input_file: &str, output_dir: &str) -> Result<()> {
    use indicatif::{ProgressBar, ProgressStyle};
    
    let content = std::fs::read_to_string(input_file)?;
    let emails: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();
    
    println!("\n{} correos a analizar", emails.len());
    std::fs::create_dir_all(output_dir)?;
    
    let pb = ProgressBar::new(emails.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}")
            .unwrap()
    );
    
    for email in emails {
        pb.set_message(format!("Analizando: {}", email));
        
        let output_file = format!("{}/{}.json", output_dir, email.replace("@", "_at_"));
        match scan_email(email, false, &output_file).await {
            Ok(_) => {},
            Err(e) => error!("Error analizando {}: {}", email, e),
        }
        
        pb.inc(1);
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await; // Rate limiting
    }
    
    pb.finish_with_message("Completado");
    println!("\n{}", "✨ Análisis batch completado".green().bold());
    
    Ok(())
}

async fn check_breach(email: &str) -> Result<()> {
    println!("\n{}", "🔓 Verificando brechas de datos...".cyan().bold());
    
    let breach_checker = BreachChecker::new();
    let breaches = breach_checker.check(email).await?;
    
    if breaches.is_empty() {
        println!("\n✅ {}", "No se encontraron brechas conocidas para este correo".green());
    } else {
        println!("\n⚠️  {} brechas encontradas:\n", breaches.len());
        
        for (i, breach) in breaches.iter().enumerate() {
            println!("{}", format!("━━━ Brecha #{} ━━━", i + 1).yellow());
            println!("Nombre: {}", breach.name.red().bold());
            println!("Fecha: {}", breach.breach_date);
            println!("Datos comprometidos: {}", breach.data_classes.join(", "));
            if let Some(desc) = &breach.description {
                println!("Descripción: {}", desc);
            }
            println!();
        }
    }
    
    Ok(())
}

async fn check_domain(domain: &str) -> Result<()> {
    println!("\n{}", "🌐 Analizando dominio...".cyan().bold());
    
    let domain_analyzer = DomainAnalyzer::new();
    let info = domain_analyzer.analyze_domain(domain).await?;
    
    println!("\n{}", "Información del dominio:".yellow());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Dominio: {}", info.domain.cyan().bold());
    println!("País: {:?}", info.country);
    println!("Es gratuito: {}", if info.is_disposable { "Sí ⚠️".yellow() } else { "No ✅".green() });
    
    println!("\nRegistros MX ({}):", info.mx_records.len());
    for mx in &info.mx_records {
        println!("  • {} (prioridad: {})", mx.exchange, mx.preference);
    }
    
    if !info.txt_records.is_empty() {
        println!("\nRegistros TXT:");
        for txt in &info.txt_records {
            println!("  • {}", txt);
        }
    }
    
    Ok(())
}

async fn forensic_investigation(email: &str, output: &str) -> Result<()> {
    println!("\n{}", "🔬 INVESTIGACIÓN FORENSE AVANZADA".red().bold());
    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".red());
    
    // Verificar si hay API keys configuradas
    let has_dehashed = std::env::var("DEHASHED_API_KEY").is_ok();
    let has_emailrep = std::env::var("EMAILREP_API_KEY").is_ok();
    let has_hunter = std::env::var("HUNTER_API_KEY").is_ok();
    let has_leakcheck = std::env::var("LEAKCHECK_API_KEY").is_ok();
    
    println!("\n{}", "📡 Estado de APIs:".yellow());
    println!("   Dehashed: {}", if has_dehashed { "✅ Configurada".green() } else { "❌ No configurada".red() });
    println!("   EmailRep: {}", if has_emailrep { "✅ Configurada".green() } else { "⚠️  Usando versión limitada".yellow() });
    println!("   Hunter.io: {}", if has_hunter { "✅ Configurada".green() } else { "❌ No configurada".red() });
    println!("   LeakCheck: {}", if has_leakcheck { "✅ Configurada".green() } else { "❌ No configurada".red() });
    
    if !has_dehashed && !has_leakcheck {
        println!("\n{}", "⚠️  ADVERTENCIA:".yellow().bold());
        println!("   Sin API keys de bases de brechas, la información será limitada.");
        println!("   Para obtener datos completos (teléfono, nombre, IPs), necesitas:");
        println!("   - DEHASHED_API_KEY (recomendado)");
        println!("   - LEAKCHECK_API_KEY");
        println!("\n   Configúralas en variables de entorno o archivo .env");
        println!("\n   Presiona Enter para continuar con búsqueda limitada...");
        
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
    }
    
    // Ejecutar investigación
    let investigator = ForensicInvestigator::new();
    let report = investigator.investigate(email).await?;
    
    // Guardar reporte
    std::fs::write(output, serde_json::to_string_pretty(&report)?)?;
    
    println!("\n{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
    println!("{}", "✅ INVESTIGACIÓN COMPLETADA".green().bold());
    println!("   Reporte guardado: {}", output.cyan());
    println!("   Puntos de datos: {}", report.investigation_summary.total_data_points.to_string().cyan());
    println!("   Nivel de confianza: {}", report.investigation_summary.confidence_level.cyan());
    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
    
    Ok(())
}

fn print_banner() {
    let banner = r#"
╔═══════════════════════════════════════════════════════════╗
║                                                           ║
║   ███████╗███╗   ███╗ █████╗ ██╗██╗      ██████╗        ║
║   ██╔════╝████╗ ████║██╔══██╗██║██║     ██╔═══██╗       ║
║   █████╗  ██╔████╔██║███████║██║██║     ██║   ██║       ║
║   ██╔══╝  ██║╚██╔╝██║██╔══██║██║██║     ██║   ██║       ║
║   ███████╗██║ ╚═╝ ██║██║  ██║██║███████╗╚██████╔╝       ║
║   ╚══════╝╚═╝     ╚═╝╚═╝  ╚═╝╚═╝╚══════╝ ╚═════╝        ║
║                                                           ║
║              ██████╗ ███████╗██╗███╗   ██╗████████╗     ║
║             ██╔═══██╗██╔════╝██║████╗  ██║╚══██╔══╝     ║
║             ██║   ██║███████╗██║██╔██╗ ██║   ██║        ║
║             ██║   ██║╚════██║██║██║╚██╗██║   ██║        ║
║             ╚██████╔╝███████║██║██║ ╚████║   ██║        ║
║              ╚═════╝ ╚══════╝╚═╝╚═╝  ╚═══╝   ╚═╝        ║
║                                                           ║
║          Herramienta OSINT Ética v0.1.0                  ║
║          Investigación de Correos Maliciosos             ║
║                                                           ║
╚═══════════════════════════════════════════════════════════╝
    "#;
    
    println!("{}", banner.cyan());
}

fn print_disclaimer() {
    println!("{}", "\n⚠️  ADVERTENCIA LEGAL Y ÉTICA".yellow().bold());
    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".yellow());
    println!("Esta herramienta está diseñada EXCLUSIVAMENTE para:");
    println!("  • Investigación de seguridad autorizada");
    println!("  • Análisis de amenazas cibernéticas");
    println!("  • Auditorías de seguridad con consentimiento");
    println!("  • Uso por autoridades competentes");
    println!("\n{}", "PROHIBIDO:".red().bold());
    println!("  • Uso para acoso, doxxing o intimidación");
    println!("  • Recopilación no autorizada de datos personales");
    println!("  • Violación de términos de servicio");
    println!("  • Cualquier actividad ilegal");
    println!("\n{}", "El usuario es responsable del uso de esta herramienta.".red());
    println!("{}", "Todas las operaciones son registradas para auditoría.\n".yellow());
}
