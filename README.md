# 📧 EmailOSINT

Herramienta OSINT ética desarrollada en Rust para investigación de correos electrónicos maliciosos, diseñada específicamente para equipos de seguridad gubernamentales y corporativos.

## ⚠️ Advertencia Legal

Esta herramienta está diseñada EXCLUSIVAMENTE para:

- ✅ Investigación de seguridad autorizada
- ✅ Análisis de amenazas cibernéticas
- ✅ Auditorías de seguridad con consentimiento explícito
- ✅ Uso por autoridades competentes con autorización legal

**PROHIBIDO su uso para:**
- ❌ Acoso, doxxing o intimidación
- ❌ Recopilación no autorizada de datos personales
- ❌ Violación de términos de servicio
- ❌ Cualquier actividad ilegal

**El usuario es completamente responsable del uso de esta herramienta. Todas las operaciones son registradas para auditoría.**

## 🚀 Características

### Análisis Completo

- **Validación de Email**: Verificación de formato, sintaxis y estructura
- **Verificación de Brechas**: Consulta bases de datos de brechas conocidas (HIBP compatible)
- **Análisis de Dominio**: 
  - Registros MX, TXT, SPF, DMARC
  - Detección de dominios desechables
  - Verificación de blacklists DNS
- **Búsqueda en Redes Sociales**: 
  - GitHub, Twitter/X, LinkedIn
  - Gravatar, PGP Key Servers
- **Análisis de Reputación**:
  - Score de 0-100
  - Nivel de riesgo (bajo, medio, alto)
  - Verificación en blacklists
- **Generación de Reportes**: JSON y HTML con análisis detallado

### Capacidades de Seguridad

- 🔒 Todas las operaciones son registradas para auditoría
- ⚡ Alto rendimiento gracias a Rust
- 🔄 Análisis batch de múltiples correos
- 📊 Reportes HTML interactivos y profesionales
- 🌐 Consultas DNS asíncronas
- 🛡️ Rate limiting integrado para respetar APIs

## 📦 Instalación

### Requisitos

- Rust 1.70+ ([Instalar Rust](https://rustup.rs/))
- OpenSSL/LibSSL (para conexiones HTTPS)

### Linux/macOS

```bash
# Clonar el repositorio
git clone <repository-url>
cd email_osint

# Compilar en modo release (optimizado)
cargo build --release

# El binario estará en target/release/email_osint
./target/release/email_osint --help
```

### Compilación Optimizada

```bash
# Compilación con optimizaciones máximas
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## 🎯 Uso

### Analizar un Solo Correo

```bash
# Análisis básico
email_osint scan --email ejemplo@dominio.com

# Análisis con reporte HTML
email_osint scan --email ejemplo@dominio.com --html --output reporte.json

# El reporte se guardará como reporte.json y reporte.html
```

### Análisis Batch

```bash
# Crear archivo con lista de correos
cat > emails.txt << EOF
correo1@ejemplo.com
correo2@ejemplo.com
correo3@ejemplo.com
EOF

# Ejecutar análisis batch
email_osint batch --file emails.txt --output reportes/
```

### Verificar Solo Brechas

```bash
email_osint check-breach --email ejemplo@dominio.com
```

### Analizar Solo Dominio

```bash
email_osint check-domain --domain ejemplo.com
```

## 📊 Formato de Reportes

### Reporte JSON

```json
{
  "email": "ejemplo@dominio.com",
  "timestamp": "2024-12-06T20:00:00Z",
  "validation": {
    "is_valid": true,
    "local_part": "ejemplo",
    "domain": "dominio.com",
    "is_disposable": false,
    "is_role_based": false
  },
  "breaches": [...],
  "domain_info": {
    "domain": "dominio.com",
    "has_mx": true,
    "mx_records": [...],
    "is_disposable": false
  },
  "reputation": {
    "score": 85,
    "risk_level": "low"
  },
  "summary": {
    "risk_assessment": "low",
    "total_breaches": 0,
    "is_suspicious": false,
    "recommendations": [...]
  }
}
```

### Reporte HTML

El reporte HTML incluye:

- 🎯 Resumen ejecutivo con visualización de riesgo
- 📊 Score de reputación visual
- ⚠️ Recomendaciones prioritarias
- 🌐 Análisis detallado del dominio
- 🔓 Lista de brechas detectadas
- 👤 Perfiles sociales encontrados
- 📱 Diseño responsive y profesional

## 🔧 Configuración Avanzada

### Variables de Entorno

```bash
# Nivel de logging (opcional)
export RUST_LOG=info  # debug, info, warn, error

# API Key para HaveIBeenPwned (opcional pero recomendado)
export HIBP_API_KEY=tu_api_key_aqui
```

### Obtener API Keys

1. **HaveIBeenPwned API**: 
   - Visita [haveibeenpwned.com/API/Key](https://haveibeenpwned.com/API/Key)
   - La API key se usa para consultas automatizadas de brechas
   - Costo: ~$3.50 USD/mes

## 📁 Estructura del Proyecto

```
email_osint/
├── src/
│   ├── main.rs              # Punto de entrada y CLI
│   ├── modules/             # Módulos de análisis
│   │   ├── validator.rs     # Validación de emails
│   │   ├── breach_checker.rs # Verificación de brechas
│   │   ├── domain_analyzer.rs # Análisis DNS
│   │   ├── social_search.rs  # Búsqueda en redes sociales
│   │   └── reputation.rs     # Score de reputación
│   └── utils/               # Utilidades
│       ├── report.rs        # Generador de reportes
│       └── logger.rs        # Sistema de auditoría
├── audit_logs/              # Logs de auditoría (creado automáticamente)
├── reports/                 # Reportes generados (creado automáticamente)
├── Cargo.toml              # Dependencias
└── README.md               # Esta documentación
```

## 🔍 Ejemplos de Casos de Uso

### Investigación de Phishing

```bash
# Analizar correo sospechoso de phishing
email_osint scan --email sospechoso@ejemplo.com --html

# Verificar reputación del dominio
email_osint check-domain --domain ejemplo.com
```

### Auditoría de Seguridad

```bash
# Verificar si correos corporativos han sido comprometidos
email_osint batch --file correos_corporativos.txt --output auditoria/
```

### Investigación de Amenazas

```bash
# Análisis completo de correo malicioso reportado
email_osint scan --email amenaza@malicioso.com --html --output investigacion.json
```

## 🛠️ Desarrollo

### Ejecutar Tests

```bash
# Ejecutar todos los tests
cargo test

# Ejecutar tests con output
cargo test -- --nocapture

# Ejecutar tests de un módulo específico
cargo test validator
```

### Linting

```bash
# Verificar código con clippy
cargo clippy -- -D warnings

# Formatear código
cargo fmt
```

### Compilación para Producción

```bash
# Compilar con todas las optimizaciones
cargo build --release

# Verificar tamaño del binario
ls -lh target/release/email_osint

# Strip symbols para reducir tamaño
strip target/release/email_osint
```

## 📈 Benchmarks

En un sistema moderno (CPU 8 cores, 16GB RAM):

- Análisis individual: ~2-5 segundos
- Análisis batch (100 emails): ~5-8 minutos (con rate limiting)
- Generación de reporte HTML: <100ms

## 🤝 Contribuciones

Este es un proyecto interno de seguridad. Las contribuciones están limitadas a personal autorizado.

## 📜 Licencia

Uso restringido - Solo para personal autorizado de seguridad.

## 🔐 Seguridad y Privacidad

- ✅ No almacena datos sensibles en disco (solo logs de auditoría)
- ✅ Todas las operaciones son registradas
- ✅ Respeta rate limits de APIs
- ✅ No realiza acciones intrusivas
- ✅ Cumple con principios de OSINT ético

## 📞 Soporte

Para soporte técnico o reportar problemas de seguridad, contactar al equipo de seguridad interno.

## 🔄 Actualizaciones

### v0.1.0 (Actual)
- ✨ Lanzamiento inicial
- ✅ Análisis completo de emails
- ✅ Verificación de brechas
- ✅ Análisis DNS y reputación
- ✅ Búsqueda en redes sociales
- ✅ Generación de reportes HTML/JSON
- ✅ Sistema de auditoría

---

**⚖️ Recordatorio**: Esta herramienta debe usarse únicamente para fines legítimos de seguridad y con la autorización apropiada. El mal uso de esta herramienta puede resultar en consecuencias legales.
