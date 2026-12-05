# 01 · Arquitectura

## Stack

| Capa | Elección | Por qué |
|---|---|---|
| Lenguaje del servidor | Rust (edición 2024) | Bajo consumo de memoria, binario único, tipos fuertes para el dominio |
| Runtime async | `tokio` | Estándar de facto |
| HTTP | `axum` | Encima de tokio/hyper, simple, mantenido por el equipo de tokio |
| PostgreSQL | `sqlx` (driver y pool) con un constructor de SQL propio en `forja-db` | `sqlx` aporta pool, tipos y TLS; el SQL dinámico del ORM lo genera Forja con parámetros siempre enlazados |
| Base de datos | PostgreSQL 16 o superior | La única base soportada; se aprovechan `jsonb`, `ON CONFLICT`, `SKIP LOCKED` y `LISTEN/NOTIFY` |
| Decimales | `rust_decimal` ↔ `numeric` | Nada de `f64` para dinero ni cantidades |
| Serialización | `serde`, `serde_json`, `toml` | |
| Logs y trazas | `tracing` + OpenTelemetry opcional | Cada consulta SQL queda en un span con su duración |
| Contraseñas | `argon2` | |
| Reportes PDF | Typst embebido (`typst` como librería) | Rápido, sin navegador ni wkhtmltopdf, plantillas legibles |
| Traducciones | Archivos `.po` (gettext) | Ya los conocen los traductores de Odoo |
| Cliente web | React + Vite + TypeScript + TanStack Query + Tailwind + Radix | Stack probado en producción; atrae a más contribuidores que un frontend en Rust/WASM |

Toda dependencia se revisa antes de entrar (antigüedad, uso, mantenedores, avisos de seguridad) y se fija en `Cargo.lock` y `pnpm-lock.yaml`.

## Procesos

Hay un único binario `forja` con subcomandos:

```
forja serve        # HTTP + workers de trabajos + cron en el mismo proceso
forja serve --role http      # solo HTTP (para escalar horizontalmente)
forja serve --role worker    # solo trabajos en segundo plano y cron
forja db create <nombre>     # crea la base e instala base
forja module install sale    # instala módulos (sincroniza esquema, carga datos)
forja module upgrade --all   # aplica migraciones de módulos
forja shell                  # REPL de consultas sobre el registro (diagnóstico)
```

En una instalación pequeña corre un solo proceso. Para escalar se levantan varios procesos `--role http` sin estado detrás de un balanceador y uno o más `--role worker`. No hay sesiones en memoria: las sesiones viven en PostgreSQL (tabla `session`) con caché local de corta duración.

## Una base por cliente

- Una base de datos = un cliente (como en Odoo). Dentro de ella, el multiempresa se maneja con `company_id`.
- Para un SaaS, un pooler (pgdog o PgBouncer) enruta por nombre de base. Así un proceso `forja` atiende a muchas bases con un pool por base que se crea al usarse y se cierra si queda inactivo.
- El registro de modelos se construye una vez por **conjunto de módulos instalados**, no por base: las bases con los mismos módulos comparten registro en memoria.

Se descarta un esquema compartido con `tenant_id` para la versión 1. Complica todos los índices y consultas, y un proceso Rust liviano con pool por base escala bien hasta cientos de bases por servidor.

## Flujo de una petición

```
HTTP (axum)
  └─ autenticación (cookie de sesión o token API)
      └─ Ctx { db, tx, user, company, companies_allowed, lang, tz, cache }
          └─ API genérica  /api/v1/{model}/{op}   o   ruta tipada de un módulo
              └─ ORM: permisos de modelo → dominio + regla de compañía → SQL
                  └─ cadena de overrides del método (módulos en orden de dependencia)
                      └─ COMMIT (o ROLLBACK) y luego los eventos post-commit
```

- **Una transacción por petición, en `READ COMMITTED`.** Los bloqueos son explícitos (`FOR UPDATE`) solo en las operaciones que lo necesitan (numeración, reservas de stock). No se reintenta la petición completa como hace Odoo.
- **Nada externo dentro de la transacción:** correos, SUNAT, webhooks y PDF pesados se encolan como trabajos y salen después del commit (patrón outbox: el trabajo se inserta en la misma transacción y se ejecuta solo si hubo commit).

## Trabajos en segundo plano y cron

- Tabla `job` en PostgreSQL. Los workers toman trabajos con `SELECT … FOR UPDATE SKIP LOCKED`, con reintentos con espera creciente y un tope de intentos.
- Los cron son filas en `cron` que generan trabajos; el mismo mecanismo de bloqueo evita ejecuciones dobles con varios workers.
- Cada módulo registra sus handlers por nombre (`stock.recompute_forecast`, `sale.send_quotation`).

## Tiempo real

`LISTEN/NOTIFY` de PostgreSQL → el proceso HTTP → Server-Sent Events al navegador. Sirve para notificaciones y para refrescar vistas abiertas. No hace falta Redis.

## Archivos adjuntos

- Los binarios nunca se guardan en la base. La tabla `attachment` guarda los metadatos y el contenido va a un almacenamiento por direcciones de contenido (hash SHA-256): disco local o S3 compatible, según configuración.
- La deduplicación sale gratis: dos adjuntos con el mismo hash comparten archivo.

## Reportes

Las plantillas Typst viven en cada módulo (`reports/sale_order.typ`) y reciben datos como JSON. El PDF se genera en el proceso, sin navegador. La herencia de reportes se hace con bloques nombrados (ver doc 02).

## Estructura del repositorio

```
forja/
├── Cargo.toml                 # workspace
├── Makefile                   # toolchain en Docker
├── crates/
│   ├── forja-core/            # metadatos: valores, campos, modelos, dominios, grafo de módulos (sin base de datos)
│   ├── forja-orm/             # registro, cadenas de herencia, Environment, SQL por conjuntos, sincronización de esquema
│   ├── forja-views/           # XML: árbol, XPath, herencia de vistas, archivos de datos, expresiones
│   ├── forja-macros/          # #[model], #[extend], #[methods], #[api], #[override_of]
│   ├── forja-loader/          # módulos solo XML, ir.model.data, instalación, vistas resueltas
│   └── forja-cli/             # binario `forja`: module-install, view, db-sync, inspect, bench
├── modules/
│   └── base/                  # res.company, res.partner, ir.module.module, ir.model.data, ir.ui.view
├── addons/
│   └── partner_industry/      # ejemplo de módulo solo XML
├── bench/                     # el mismo benchmark para Odoo (odoo shell)
└── docs/
```

Crates previstos para las fases siguientes: `forja-security` (usuarios, grupos, permisos), `forja-jobs` (cola, cron, outbox), `forja-report` (Typst) y `forja-server` (axum, API, SSE, MCP).

### Estructura de un módulo

```
modules/sale/
├── Cargo.toml
├── manifest.toml              # nombre, versión, dependencias, auto_install, datos a cargar
├── src/
│   ├── lib.rs                 # impl Module for Sale
│   ├── models/
│   │   ├── sale_order.rs      # un modelo por archivo
│   │   └── sale_order_line.rs
│   └── services/
│       └── order_confirmation.rs
├── views/sale_order.xml
├── security/access.csv
├── data/sequences.csv
├── reports/sale_order.typ
├── i18n/es.po
└── migrations/
    └── 1.1.0/pre.sql
```

`manifest.toml`:

```toml
name = "sale"
version = "1.0.0"
summary = "Quotations and sales orders"
depends = ["product", "tax"]
data = ["security/access.csv", "data/sequences.csv", "views/sale_order.xml"]
demo = ["demo/sale_order.csv"]
```

## Despliegue

- Imagen Docker distroless con el binario estático y los assets del cliente web embebidos (`rust-embed`). Meta: imagen de menos de 40 MB y menos de 80 MB de RAM en reposo con los módulos v1.
- `docker compose up` con dos servicios: `forja` y `postgres`.
- Configuración por variables de entorno o `forja.toml`.

## Compilación y módulos de terceros

En Rust no hay carga dinámica estable de código, así que un módulo con lógica se **compila dentro del binario**. Para que eso no sea una barrera, hay tres niveles:

1. **Módulos declarativos (sin compilar):** carpeta con `manifest.toml`, campos y vistas en XML (`<model inherit="...">`, `<record model="ir.ui.view">` con `inherit_id` y `xpath`), CSV de permisos y datos. Cubren la mayoría de personalizaciones: campos nuevos, vistas, menús, permisos y datos. Se instalan copiando la carpeta en `addons_path`.
2. **Módulos Rust:** crates del workspace. Una distribución se arma con `forja build --modules base,sale,stock,mi_modulo`, que genera el `main.rs` con la lista de módulos y compila. Pensado para CI (una imagen Docker por distribución).
3. **Módulos WASM (fase posterior):** componentes WebAssembly con wasmtime, para lógica de terceros sin recompilar y aislada. El API de hooks se diseña desde el inicio para poder exponerse a WASM.
