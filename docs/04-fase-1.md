# 04 · Fase 1: base completa, API y cliente web

## Qué está construido

| Pieza | Dónde | Qué hace |
|---|---|---|
| Modelos de `base` | `modules/base` | `res.users`, `res.groups` (con `implied_ids`), `ir.model.access`, `ir.ui.menu`, `ir.actions.act_window`, `auth.session`, `audit.log`, `res.currency`, `res.country`, `ir.sequence` además de compañías, contactos, vistas, módulos e identificadores externos |
| Datos | `modules/base/data`, `security/ir.model.access.csv` | Compañía principal, monedas (PEN, USD, EUR), países, grupos *Usuario interno* y *Administrador*, usuario `admin`, permisos por grupo, vistas, menús y acciones |
| Seguridad | `crates/forja-security` | Contraseñas Argon2id, tokens de sesión aleatorios con solo su SHA-256 en la base, grupos con herencia (`implied_ids`) en una consulta recursiva, permisos de modelo por grupo |
| API | `crates/forja-server` | El contrato de [03 API](03-api.md): sesión con cookie HttpOnly, menús filtrados por grupo y permiso, metadatos traducidos, vistas resueltas o generadas, CRUD, `name_search`, llamadas a métodos `#[api]`, auditoría de cada cambio, OpenAPI |
| Traducciones | `forja-loader` | `.po` por módulo (compilados y solo XML), `forja i18n-export <módulo>` genera el `.pot`, el idioma del usuario (`es_PE` → `es`) traduce etiquetas, opciones, menús y textos de vistas |
| ORM | `forja-orm` | Búsquedas ocultan archivados (`active = false`) salvo que el dominio mencione `active`, como el `active_test` de Odoo |
| Datos XML | `forja-views`, `forja-loader` | Archivos CSV al estilo Odoo (`modelo.csv`, columnas `campo:id`) y `refs="a,b"` para many2many |
| Cliente web | `web/` | React + Vite + TypeScript + Tailwind + TanStack Query: login, menú, lista, kanban, formulario con widgets por tipo, expresiones `invisible`/`readonly`/`required`, búsqueda, paginación |

## Probarlo

```
make db-up
make cargo ARGS="run -p forja-cli -- --database-url postgres://forja:forja@127.0.0.1:55432/forja_demo --addons-path addons module-install partner_industry"
FORJA_PASSWORD='una-clave-larga' make cargo ARGS="run -p forja-cli -- --database-url postgres://forja:forja@127.0.0.1:55432/forja_demo user-password admin"
make web-install && make web-build
make serve ARGS="--database-url ..."   # o: forja serve --listen 127.0.0.1:8090 --web-dir web/dist
```

Abrir http://127.0.0.1:8090 e ingresar con `admin`.

## Decisiones

- Los permisos de modelo se verifican en la frontera de la API. Dentro del servidor, el código de los módulos trabaja como `sudo`, salvo la regla de compañía, que el ORM aplica siempre en búsquedas, lecturas y escrituras.
- El hash de contraseña y el token de sesión son campos `sensitive`: no salen en la API ni se pueden escribir desde ella.
- Cada `create`, `write`, `unlink` y llamada a método de escritura deja una entrada en `audit.log` con usuario, modelo, ids y valores enviados.
