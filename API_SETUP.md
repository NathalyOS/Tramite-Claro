# 🔑 Configuración de APIs para Investigación Forense Avanzada

Este documento explica cómo configurar las API keys necesarias para acceder a todas las capacidades avanzadas de EmailOSINT.

## 📋 APIs Disponibles

### 1. **Dehashed** (RECOMENDADO) 🌟
**Propósito:** Búsqueda en miles de millones de registros de brechas de datos

**Información que proporciona:**
- 📧 Emails asociados
- 📱 Números de teléfono
- 👤 Nombres reales
- 🏠 Direcciones físicas
- 🔑 Contraseñas/hashes
- 🌐 Direcciones IP
- 🔐 Usernames adicionales

**Costo:** ~$10 USD por 100 búsquedas

**Cómo obtenerla:**
1. Visita: https://dehashed.com/
2. Crea una cuenta
3. Compra créditos
4. Genera una API key en tu dashboard

**Configuración:**
```bash
export DEHASHED_API_KEY="tu_api_key_aqui"
```

---

### 2. **LeakCheck**
**Propósito:** Base de datos alternativa de brechas

**Información que proporciona:**
- Similar a Dehashed
- Búsqueda en dumps recientes
- Datos de brechas rusas/internacionales

**Costo:** ~$5 USD por 100 búsquedas

**Cómo obtenerla:**
1. Visita: https://leakcheck.io/
2. Registrate
3. Compra plan API
4. Copia tu API key

**Configuración:**
```bash
export LEAKCHECK_API_KEY="tu_api_key_aqui"
```

---

### 3. **EmailRep.io**
**Propósito:** Inteligencia y reputación de emails

**Información que proporciona:**
- Score de reputación
- Actividad maliciosa
- Referencias en spam
- Credenciales filtradas
- Actividad sospechosa

**Costo:** 
- Gratuito: 100 búsquedas/mes (limitado)
- Pagado: $29 USD/mes ilimitado

**Cómo obtenerla:**
1. Visita: https://emailrep.io/
2. Registrate (opcional para versión gratuita)
3. Para plan pagado: compra subscription
4. Obtén API key en settings

**Configuración:**
```bash
export EMAILREP_API_KEY="tu_api_key_aqui"
```

---

### 4. **Hunter.io**
**Propósito:** Verificación y validación de emails

**Información que proporciona:**
- Verificación de email
- Score de deliverabilidad
- Si es webmail
- Si acepta todos los correos
- Si está bloqueado

**Costo:**
- Gratuito: 25 búsquedas/mes
- Pagado: desde $49 USD/mes

**Cómo obtenerla:**
1. Visita: https://hunter.io/
2. Crea cuenta
3. Ve a API section
4. Copia tu API key

**Configuración:**
```bash
export HUNTER_API_KEY="tu_api_key_aqui"
```

---

## 🚀 Configuración Rápida

### Método 1: Variables de Entorno

```bash
# En Linux/macOS, agregar a ~/.bashrc o ~/.zshrc
export DEHASHED_API_KEY="tu_key"
export LEAKCHECK_API_KEY="tu_key"
export EMAILREP_API_KEY="tu_key"
export HUNTER_API_KEY="tu_key"

# Recargar configuración
source ~/.bashrc  # o source ~/.zshrc
```

### Método 2: Archivo .env

Crea un archivo `.env` en el directorio de EmailOSINT:

```bash
# .env
DEHASHED_API_KEY=tu_key_aqui
LEAKCHECK_API_KEY=tu_key_aqui
EMAILREP_API_KEY=tu_key_aqui
HUNTER_API_KEY=tu_key_aqui
```

Luego carga las variables:

```bash
# Usando dotenv
cargo install dotenv-cli
dotenv email_osint forensic -e correo@ejemplo.com

# O manualmente
export $(cat .env | xargs)
```

---

## 💰 Presupuesto Recomendado

Para un equipo de seguridad gubernamental:

**Setup Mínimo** (~$50 USD/mes):
- Dehashed: $10/mes (100 búsquedas)
- EmailRep: Gratuito (100/mes)
- Hunter: Gratuito (25/mes)
- **Total:** ~$10/mes + búsquedas adicionales según necesidad

**Setup Profesional** (~$150 USD/mes):
- Dehashed: $50/mes (500 búsquedas)
- LeakCheck: $20/mes (400 búsquedas)
- EmailRep Pro: $29/mes (ilimitado)
- Hunter Starter: $49/mes (500/mes)
- **Total:** $148/mes

**Setup Enterprise** (~$500+ USD/mes):
- Dehashed Enterprise
- LeakCheck Enterprise
- EmailRep Enterprise
- Hunter Growth/Business
- APIs adicionales según necesidad

---

## 🧪 Verificar Configuración

Ejecuta este comando para verificar que las APIs están configuradas:

```bash
email_osint forensic -e test@example.com

# El programa mostrará el estado de cada API:
# ✅ = Configurada y funcionando
# ❌ = No configurada
# ⚠️  = Configurada pero con errores
```

---

## 🔒 Seguridad de las API Keys

**IMPORTANTE:**

1. ❌ **NUNCA** compartas tus API keys
2. ❌ **NUNCA** las subas a GitHub/repositorios públicos
3. ✅ Usa variables de entorno o archivos .env
4. ✅ Agrega `.env` a tu `.gitignore`
5. ✅ Rota las keys periódicamente
6. ✅ Monitorea el uso para detectar accesos no autorizados

---

## 🆘 Alternativas Gratuitas

Si no puedes pagar APIs, la herramienta aún funciona con:

- ✅ Validación de emails (incluida)
- ✅ Análisis DNS completo (incluido)
- ✅ Búsqueda en redes sociales (incluida)
- ✅ Sistema de reputación básico (incluido)
- ✅ HaveIBeenPwned público (limitado, sin API key)

La investigación forense avanzada tendrá información limitada pero aún útil.

---

## 📞 Soporte

Si tienes problemas configurando las APIs:

1. Verifica que las keys estén correctas (sin espacios extra)
2. Confirma que las variables de entorno estén cargadas: `echo $DEHASHED_API_KEY`
3. Revisa los logs de auditoría: `cat audit_logs/audit.jsonl`
4. Contacta al soporte del proveedor de API

---

## 📝 Ejemplo de Uso Completo

```bash
# 1. Configurar variables
export DEHASHED_API_KEY="dh_abc123xyz"
export EMAILREP_API_KEY="er_def456uvw"

# 2. Ejecutar investigación forense
email_osint forensic --email sospechoso@example.com --output investigacion.json

# 3. Revisar resultados
cat investigacion.json | jq '.phone_numbers, .associated_names'
```

---

**Última actualización:** Diciembre 2026
**Versión EmailOSINT:** 0.2.0
