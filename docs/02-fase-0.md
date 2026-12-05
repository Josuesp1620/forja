# 02 · Fase 0: núcleo

Estado al 5 de diciembre de 2026. Todo corre con `make test`, `make lint` y `make bench`.

## Qué está construido

| Pieza | Crate | Qué hace |
|---|---|---|
| Metadatos | `forja-core` | `Value`, `FieldValues`, 13 tipos de campo, `ModelDefinition`, `ModelExtension`, dominios de Odoo (`DomainParser`), `ModuleGraph` con orden determinista y módulos `auto_install` |
| Registro y herencia | `forja-orm` | `RegistryBuilder` une campos de todos los módulos en orden de dependencias y arma cadenas de métodos; `NextMethod` es el `super()` |
| Ejecución | `forja-orm` | `Environment` (una transacción), `RecordSet` con `read`, `write`, `unlink`, `call`; búsqueda con regla de compañía |
| SQL | `forja-orm` | Dominio a SQL con la semántica de nulos de Odoo, rutas `partner_id.city`, `any`; INSERT y UPDATE masivos con `unnest`; identificadores validados y valores siempre como parámetros |
| Campos calculados | `forja-orm` | Mismo registro (con dependencias encadenadas) y agregados (`sum`, `count`, `min`, `max`) refrescados con un UPDATE por grupo |
| Esquema | `forja-orm` | `SchemaSynchronizer`: crea tablas, columnas, claves foráneas, índices y tablas many2many; nunca borra |
| XML | `forja-views` | XPath (subconjunto), herencia de vistas con `before`, `after`, `inside`, `replace`, `attributes`, `move`; resolución por prioridad; archivos de datos `<forja>`/`<odoo>`; expresiones `invisible="..."` compiladas a JSON |
| CLI | `forja-cli` | `forja db-sync`, `forja inspect res.partner.archive`, `forja bench` |
| Módulo | `modules/base` | `res.company`, `res.partner`, método `archive` |

Tests: 78 (8 core, 12 ORM contra PostgreSQL, 58 vistas). Binario release: 6,8 MB.

## Benchmark contra Odoo 19

Mismo servidor, mismo PostgreSQL 17 de desarrollo, base nueva con solo `base` en Odoo 19.0-20261015 y en Forja. 100.000 contactos, ejecutados con `bench/odoo_partner_bench.py` en `odoo shell` y con `forja bench --records 100000`.

| Paso | Odoo 19 | Forja | Consultas Odoo → Forja |
|---|---:|---:|---:|
| Crear 100.000 contactos en una llamada | 43.882 ms | 1.065 ms | 2.009 → 10 |
| Búsqueda ilike + conteo (vista lista) | 113 ms | 100 ms | 2 → 2 |
| Leer una página de 80 | 0,8 ms | 0,9 ms | 1 → 1 |
| Escribir un campo en 10.000 contactos | 695 ms | 159 ms | 211 → 1 |

Lectura y búsqueda empatan: ahí manda PostgreSQL. La diferencia está en las escrituras, que es justo lo que Forja cambia. El `res.partner` de Odoo tiene más campos y cálculos que el de Forja, así que la creación no es una comparación de igual a igual; las escrituras de un campo simple sí lo son.

Con 1.000.000 de contactos, Forja crea 107.000 registros por segundo; crea 10.000 pedidos con 100.000 líneas, subtotales y totales en 1,27 s con 13 consultas, y recalcula 1.000 líneas y sus totales en 57 ms con 5 consultas.

## Pendiente para cerrar la fase 0

- Macros `#[model]`, `#[extend]`, `#[methods]` y `#[override_of]`: hoy los modelos se declaran con la API de builder, que es lo que generarán las macros.
- Cargador de módulos XML sin compilar: `forja-views` ya parsea `<model inherit>` y vistas; falta convertirlos en `ModelExtension` y guardar las vistas en `ir.ui.view`.
- Índices trigram (`pg_trgm`) para búsquedas `ilike` en campos marcados, como el `index="trigram"` de Odoo: la búsqueda de 1 millón tarda 347 ms sin él.
- Tabla de módulos instalados y `xml_id` (equivalente de `ir_model_data`).
- Reglas de compañía también en lectura y escritura por id, no solo en búsqueda.
