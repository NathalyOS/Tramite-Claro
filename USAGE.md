# 📖 Guía de Uso - EmailOSINT

## Tabla de Contenidos

1. [Instalación Rápida](#instalación-rápida)
2. [Comandos Básicos](#comandos-básicos)
3. [Casos de Uso Comunes](#casos-de-uso-comunes)
4. [Interpretación de Resultados](#interpretación-de-resultados)
5. [Mejores Prácticas](#mejores-prácticas)
6. [Solución de Problemas](#solución-de-problemas)

## Instalación Rápida

```bash
# 1. Compilar el proyecto
cargo build --release

# 2. (Opcional) Copiar a PATH del sistema
sudo cp target/release/email_osint /usr/local/bin/

# 3. Verificar instalación
email_osint --version
```

## Comandos Básicos

### 1. Análisis Individual

Analiza un solo correo electrónico con todos los módulos:

```bash
email_osint scan --email target@ejemplo.com
```

**Salida esperada:**
- Validación de formato
- Brechas de datos encontradas
- Información del dominio
- Perfiles sociales
- Score de reputación

### 2. Análisis con Reporte HTML

```bash
email_osint scan --email target@ejemplo.com --html --output reporte_completo.json
```

Esto generará:
- `reporte_completo.json` - Datos estructurados
- `reporte_completo.html` - Reporte visual navegable

### 3. Verificación Rápida de Brechas

Solo verifica si el correo aparece en brechas conocidas:

```bash
email_osint check-breach --email target@ejemplo.com
```

### 4. Análisis de Dominio

Analiza la infraestructura y reputación de un dominio:

```bash
email_osint check-domain --domain ejemplo.com
```

**Muestra:**
- Registros MX (servidores de correo)
- Registros TXT (SPF, DMARC, etc.)
- Si está en blacklists
- Si es un dominio desechable

### 5. Análisis Batch

Para investigar múltiples correos a la vez:

```bash
# 1. Crear archivo con correos (uno por línea)
cat > lista_investigacion.txt << EOF
sospechoso1@ejemplo.com
sospechoso2@ejemplo.com
amenaza@malicioso.com
EOF

# 2. Ejecutar análisis
email_osint batch --file lista_investigacion.txt --output reportes/
```

Los reportes se guardarán en `reportes/` con nombres basados en cada email.

## Casos de Uso Comunes

### Caso 1: Investigación de Email de Phishing

**Escenario:** Recibiste un reporte de phishing y necesitas investigar el remitente.

```bash
# Paso 1: Análisis completo
email_osint scan --email sospechoso@fake-bank.com --html --output phishing_caso_001.json

# Paso 2: Revisar el reporte HTML generado
firefox phishing_caso_001.html

# Paso 3: Analizar el dominio en detalle
email_osint check-domain --domain fake-bank.com
```

**Qué buscar:**
- ✅ Dominio recién registrado o sin MX records
- ✅ Score de reputación bajo (<40)
- ✅ Dominio en blacklists
- ✅ Sin SPF/DMARC configurado

### Caso 2: Auditoría de Correos Corporativos Comprometidos

**Escenario:** Necesitas verificar si correos de tu organización han sido comprometidos.

```bash
# 1. Crear lista de correos corporativos
cat > correos_corporativos.txt << EOF
empleado1@miempresa.com
empleado2@miempresa.com
admin@miempresa.com
EOF

# 2. Ejecutar análisis batch
email_osint batch --file correos_corporativos.txt --output auditoria_$(date +%Y%m%d)/

# 3. Revisar logs de auditoría
cat audit_logs/audit.jsonl | jq '.'
```

### Caso 3: Investigación de Spam Masivo

**Escenario:** Detectaste una campaña de spam y necesitas investigar los remitentes.

```bash
# 1. Extraer correos de los reportes de spam (ejemplo)
grep -oE '[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}' spam_reports.log > spammers.txt

# 2. Análisis batch
email_osint batch --file spammers.txt --output investigacion_spam/

# 3. Generar resumen con jq
for f in investigacion_spam/*.json; do
  echo "=== $(basename $f) ==="
  jq '.summary.risk_assessment, .summary.reputation_score' "$f"
done
```

### Caso 4: Verificación de Reputación de Dominio

**Escenario:** Antes de permitir emails de un nuevo dominio en tu whitelist.

```bash
email_osint check-domain --domain nuevoproveedor.com

# Verificar también un correo de prueba
email_osint scan --email contacto@nuevoproveedor.com
```

**Criterios de aprobación:**
- ✅ MX records válidos
- ✅ SPF y DMARC configurados
- ✅ No está en blacklists
- ✅ No es dominio desechable
- ✅ Score de reputación >70

## Interpretación de Resultados

### Score de Reputación

| Score | Nivel | Interpretación | Acción Recomendada |
|-------|-------|----------------|-------------------|
| 80-100 | 🟢 Bajo | Email legítimo | Proceder normalmente |
| 50-79 | 🟡 Medio | Sospechoso leve | Investigar más |
| 0-49 | 🔴 Alto | Altamente sospechoso | Bloquear/Escalar |

### Indicadores de Alerta

#### 🚨 Riesgo ALTO
- Dominio en 3+ blacklists
- Sin registros MX válidos
- Dominio desechable/temporal
- Múltiples brechas recientes (>5)

#### ⚠️ Riesgo MEDIO
- Dominio en 1-2 blacklists
- Sin SPF o DMARC
- Algunas brechas antiguas
- Score 40-70

#### ✅ Riesgo BAJO
- No está en blacklists
- SPF y DMARC configurados
- Pocas o ninguna brecha
- Score >70

### Interpretación de Brechas

**Brechas recientes (<1 año):**
- Mayor probabilidad de que las credenciales estén comprometidas
- Priorizar en investigaciones

**Brechas antiguas (>3 años):**
- Usuario puede haber cambiado contraseñas
- Menor prioridad pero documentar

**Múltiples brechas (>5):**
- Usuario no sigue buenas prácticas de seguridad
- Posible reutilización de contraseñas
- Alto riesgo

## Mejores Prácticas

### 1. Rate Limiting

**NO hacer:**
```bash
# Esto puede saturar APIs y resultar en bloqueos
for email in $(cat 1000_emails.txt); do
  email_osint scan --email $email
done
```

**SÍ hacer:**
```bash
# Usar el comando batch que tiene rate limiting integrado
email_osint batch --file 1000_emails.txt --output resultados/
```

### 2. Almacenamiento de Resultados

**Estructura recomendada:**
```
investigaciones/
├── 2024-12-06_caso_phishing_001/
│   ├── emails.txt
│   ├── reportes/
│   │   ├── email1_at_ejemplo.json
│   │   ├── email1_at_ejemplo.html
│   │   └── ...
│   └── notas_investigacion.md
└── 2024-12-07_auditoria_corporativa/
    └── ...
```

### 3. Auditoría y Documentación

**Siempre:**
- ✅ Documenta el motivo de cada investigación
- ✅ Guarda los reportes JSON para evidencia
- ✅ Revisa los logs de auditoría regularmente
- ✅ Mantén un registro de casos

**Acceder a logs de auditoría:**
```bash
# Ver últimas 10 operaciones
tail -n 10 audit_logs/audit.jsonl | jq '.'

# Buscar operaciones de un email específico
grep "target@ejemplo.com" audit_logs/audit.jsonl | jq '.'

# Filtrar por fecha
jq 'select(.timestamp | startswith("2024-12-06"))' audit_logs/audit.jsonl
```

### 4. Privacidad y Ética

**Principios:**
1. 🔒 Solo investiga con autorización explícita
2. 📝 Documenta la justificación legal
3. 🔐 Protege los reportes generados
4. ⏱️ Elimina datos cuando ya no sean necesarios
5. 🚫 No compartas información sensible

### 5. Integración con Workflows

**Ejemplo: Script de triaje automático**

```bash
#!/bin/bash
# triage_email.sh - Triaje rápido de correo sospechoso

EMAIL=$1
CASE_ID=$2

if [ -z "$EMAIL" ] || [ -z "$CASE_ID" ]; then
  echo "Uso: ./triage_email.sh <email> <caso_id>"
  exit 1
fi

# Crear directorio del caso
CASE_DIR="casos/${CASE_ID}"
mkdir -p "$CASE_DIR"

# Ejecutar análisis
echo "🔍 Analizando: $EMAIL"
email_osint scan --email "$EMAIL" --html --output "$CASE_DIR/reporte.json"

# Extraer score
SCORE=$(jq '.summary.reputation_score' "$CASE_DIR/reporte.json")
RISK=$(jq -r '.summary.risk_assessment' "$CASE_DIR/reporte.json")

# Notificar según riesgo
if [ "$SCORE" -lt 40 ]; then
  echo "🚨 ALERTA: Score bajo ($SCORE) - Riesgo: $RISK"
  echo "   Revisar reporte: $CASE_DIR/reporte.html"
elif [ "$SCORE" -lt 70 ]; then
  echo "⚠️  ADVERTENCIA: Score medio ($SCORE) - Riesgo: $RISK"
else
  echo "✅ OK: Score aceptable ($SCORE) - Riesgo: $RISK"
fi
```

**Uso:**
```bash
chmod +x triage_email.sh
./triage_email.sh sospechoso@ejemplo.com CASO_2024_001
```

## Solución de Problemas

### Error: "No se pueden resolver registros DNS"

**Causa:** Problemas de conectividad o DNS bloqueado

**Solución:**
```bash
# Verificar conectividad
ping 8.8.8.8

# Verificar DNS
nslookup google.com

# Si es necesario, configurar DNS público
echo "nameserver 8.8.8.8" | sudo tee /etc/resolv.conf
```

### Error: "API rate limit exceeded"

**Causa:** Demasiadas solicitudes en poco tiempo

**Solución:**
- Espera 5-10 minutos antes de reintentar
- Usa el comando `batch` que tiene rate limiting
- Considera obtener una API key de HIBP

### Error: "Permission denied" en audit_logs

**Causa:** Falta de permisos de escritura

**Solución:**
```bash
mkdir -p audit_logs
chmod 755 audit_logs
```

### Los reportes HTML no se ven correctamente

**Causa:** Ruta de archivo o caracteres especiales

**Solución:**
```bash
# Usar rutas absolutas
email_osint scan --email test@ejemplo.com --html --output "$(pwd)/reporte.json"

# O abrir con navegador
firefox "$(pwd)/reporte.html"
```

### Compilación lenta

**Solución:**
```bash
# Compilar solo cuando sea necesario
cargo build --release

# Para desarrollo, usar modo debug (más rápido)
cargo build
./target/debug/email_osint --help
```

## Comandos Útiles de Referencia Rápida

```bash
# Análisis rápido
email_osint scan -e correo@ejemplo.com

# Con reporte HTML
email_osint scan -e correo@ejemplo.com --html -o reporte.json

# Solo brechas
email_osint check-breach -e correo@ejemplo.com

# Solo dominio
email_osint check-domain -d ejemplo.com

# Batch
email_osint batch -f lista.txt -o reportes/

# Ver ayuda
email_osint --help
email_osint scan --help
```

## Recursos Adicionales

- [README principal](README.md) - Documentación completa
- [Código fuente](src/) - Para contribuidores
- [HaveIBeenPwned API](https://haveibeenpwned.com/API/Key) - Obtener API key

---

**Última actualización:** 2024-12-06
**Versión:** 0.1.0
