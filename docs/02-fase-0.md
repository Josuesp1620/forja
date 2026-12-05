# 02 · Fase 0: núcleo (cerrada)

Cerrada el 5 de diciembre de 2026. Todo corre con `make test`, `make lint` y `make bench`.

## Qué está construido

| Pieza | Crate | Qué hace |
|---|---|---|
| Macros | `forja-macros` | `#[model]`, `#[extend]`, `#[methods]` con `#[api]` y `#[override_of]`; registros tipados con `read_as::<T>()` |
| Metadatos | `forja-core` | `Value`, `FieldValues`, 13 tipos de campo, `ModelDefinition`, `ModelExtension`, dominios de Odoo (`DomainParser`), `ModuleGraph` con orden determinista y módulos `auto_install` |
| Registro y herencia | `forja-orm` | `RegistryBuilder` une campos de todos los módulos en orden de dependencias y arma cadenas de métodos; `NextMethod` es el `super()` |
| Ejecución | `forja-orm` | `Environment` (una transacción), `RecordSet` con `read`, `write`, `unlink`, `call`; búsqueda con regla de compañía |
| SQL | `forja-orm` | Dominio a SQL con la semántica de nulos de Odoo, rutas `partner_id.city`, `any`; INSERT y UPDATE masivos con `unnest`; identificadores validados y valores siempre como parámetros |
| Campos calculados | `forja-orm` | Mismo registro (con dependencias encadenadas) y agregados (`sum`, `count`, `min`, `max`) refrescados con un UPDATE por grupo |
| Esquema | `forja-orm` | `SchemaSynchronizer`: crea tablas, columnas, claves foráneas, índices y tablas many2many; nunca borra |
| XML | `forja-views` | XPath (subconjunto), herencia de vistas con `before`, `after`, `inside`, `replace`, `attributes`, `move`; resolución por prioridad; archivos de datos `<forja>`/`<odoo>`; expresiones `invisible="..."` compiladas a JSON |
| Cargador | `forja-loader` | Módulos solo XML (`manifest.toml` + `<model inherit>` + vistas), `ir.model.data` con `module.name`, instalación idempotente (crea la primera vez, actualiza después), vista final con todas las extensiones aplicadas |
| Permisos | `forja-orm` | Regla de compañía en búsqueda y también en lectura, escritura y borrado por id (`AccessDenied`); los recálculos internos la saltan, como `sudo` |
| Índices | `forja-orm` | `trigram_index()` crea índices GIN `pg_trgm` para `ilike`; `unique(&[...])` crea índices únicos |
| CLI | `forja-cli` | `forja module-install`, `forja view base.view_partner_form`, `forja db-sync`, `forja inspect`, `forja bench`, con `--addons-path` |
| Módulos | `modules/base`, `addons/partner_industry` | `res.company`, `res.partner`, `ir.module.module`, `ir.model.data`, `ir.ui.view`, vistas de contacto; un addon de ejemplo solo XML |

Tests: 99, entre ellos los del ORM, las macros y el cargador contra PostgreSQL real. Binario release de unos 7 MB.

## Benchmark contra Odoo 19

Mismo servidor, mismo PostgreSQL 17 de desarrollo, base nueva con solo `base` en Odoo 19.0-20261015 y en Forja. 100.000 contactos, ejecutados con `bench/odoo_partner_bench.py` en `odoo shell` y con `forja bench --records 100000`.

| Paso | Odoo 19 | Forja | Consultas Odoo → Forja |
|---|---:|---:|---:|
| Crear 100.000 contactos en una llamada | 43.882 ms | 1.065 ms | 2.009 → 10 |
| Búsqueda ilike + conteo (vista lista) | 113 ms | 100 ms | 2 → 2 |
| Leer una página de 80 | 0,8 ms | 0,9 ms | 1 → 1 |
| Escribir un campo en 10.000 contactos | 695 ms | 159 ms | 211 → 1 |

Lectura y búsqueda empatan: ahí manda PostgreSQL. La diferencia está en las escrituras, que es justo lo que Forja cambia. El `res.partner` de Odoo tiene más campos y cálculos que el de Forja, así que la creación no es una comparación de igual a igual; las escrituras de un campo simple sí lo son.

Con 1.000.000 de contactos, Forja crea 83.000 registros por segundo manteniendo el índice trigram del nombre (107.000 sin él); la búsqueda `ilike` + conteo baja de 347 ms a 76 ms con ese índice; crea 10.000 pedidos con 100.000 líneas, subtotales y totales en 1,27 s con 13 consultas, y recalcula 1.000 líneas y sus totales en 57 ms con 5 consultas.

## Así se escribe un módulo en Rust

```rust
#[model(name = "sale.order", description = "Sales order", order = "id desc")]
pub struct SaleOrder {
    pub id: i64,
    #[field(required)]
    pub partner_id: Many2one<Partner>,
    #[field(selection = [("draft", "Quotation"), ("sale", "Sales order")], default = "draft")]
    pub state: String,
    #[field(inverse = "order_id")]
    pub order_line: One2many<SaleOrderLine>,
    #[field(aggregate = "sum(order_line.price_subtotal)")]
    pub amount_untaxed: Decimal,
}

#[methods]
impl SaleOrder {
    /// Confirm the quotation
    #[api(write)]
    async fn action_confirm(environment: &mut Environment, records: RecordSet, arguments: Value) -> Result<Value, OrmError> {
        records.write(environment, FieldValues::new().with("state", "sale")).await?;
        Ok(Value::Null)
    }
}

// Otro módulo (sale_stock):
#[extend(model = "sale.order")]
pub struct SaleOrderDelivery {
    pub warehouse_id: Many2one<Warehouse>,
}

#[methods]
impl SaleOrderDelivery {
    #[override_of("action_confirm")]
    async fn action_confirm(environment: &mut Environment, records: RecordSet, arguments: Value, next: NextMethod) -> Result<Value, OrmError> {
        let result = next.call(environment, records.clone(), arguments).await?; // super()
        // crear entregas...
        Ok(result)
    }
}
```

Llamar `SaleOrder::action_confirm(...)` desde Rust recorre siempre la cadena completa de overrides, como en Odoo. `records.read_as::<SaleOrder>()` devuelve structs tipados.

## Módulos sin compilar

```
addons/partner_industry/
├── manifest.toml          # name, version, depends = ["base"], data = [...]
└── data/partner_industry.xml
```

```xml
<model inherit="res.partner">
    <field name="x_industry" type="selection" string="Industry">...</field>
</model>
<record id="view_partner_form_industry" model="ir.ui.view">
    <field name="inherit_id" ref="base.view_partner_form"/>
    <field name="arch" type="xml">
        <field name="vat" position="after">
            <field name="x_industry" invisible="not is_company"/>
        </field>
    </field>
</record>
```

```
forja --addons-path addons module-install partner_industry
forja --addons-path addons view base.view_partner_form --modules partner_industry
```

## Siguiente: fase 1

Usuarios, grupos y permisos de modelo (`access.csv`), sesiones, la API JSON genérica con OpenAPI y el cliente web React que dibuja las vistas resueltas.
