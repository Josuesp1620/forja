# Forja (nombre provisional)

ERP open source escrito en Rust. Es modular y se hereda como Odoo, pero accede a la base de datos de forma predecible, se instala con un solo binario más PostgreSQL y no esconde magia.

## Principios

1. **Familiar para quien viene de Odoo.** Modelos con nombre (`sale.order`), herencia de modelos, métodos y vistas, `manifest`, `access.csv`, vistas XML, datos CSV y traducciones `.po`.
2. **Rendimiento por diseño.** Todo acceso a datos se traduce a SQL por conjuntos (set-based), sin cascadas implícitas de recálculo ni reglas de acceso arbitrarias convertidas a SQL.
3. **Ligero.** Un binario estático (`forja`) y PostgreSQL. Sin wkhtmltopdf, sin Redis y sin broker de mensajes en la versión 1.
4. **Control explícito.** Cada extensión pasa por un punto declarado y el orden de herencia lo fija el grafo de dependencias, nunca el orden de importación ni el linker.
5. **Simple.** Si una función de Odoo existe por razones históricas y casi nadie la usa, no se copia.

## Documentos de diseño

| Documento | Contenido |
|---|---|
| [01 Arquitectura](docs/01-arquitectura.md) | Stack, procesos, flujo de una petición, estructura del repositorio, despliegue |
| [02 Fase 0](docs/02-fase-0.md) | Núcleo, benchmark contra Odoo 19 |
| [03 API](docs/03-api.md) | Contrato JSON de la API v1 |
| [04 Fase 1](docs/04-fase-1.md) | Usuarios, permisos, sesiones, API, traducciones y cliente web |

## Desarrollo

Todo corre en Docker con el Makefile:

```
make db-up                      # PostgreSQL de desarrollo en 127.0.0.1:55432
make test                       # tests (los del ORM usan la base de desarrollo)
make lint                       # rustfmt + clippy sin warnings
make bench RECORDS=1000000      # benchmark del ORM sobre una base descartable
make cargo ARGS="run -p forja-cli -- inspect res.partner"
make web-install && make web-build   # cliente web en web/dist
make serve                           # API + cliente en http://127.0.0.1:8090
```

El código, los identificadores y los mensajes de commit van en inglés. Estos documentos están en español mientras dura la etapa de diseño.
