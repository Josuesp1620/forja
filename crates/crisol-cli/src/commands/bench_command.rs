use std::sync::Arc;
use std::time::Instant;

use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::{Environment, Module, RegistryBuilder, SchemaSynchronizer, SearchOptions};
use rust_decimal::Decimal;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

use crate::bench::{BenchModule, BenchStep};
use crate::module_catalog::ModuleCatalog;

/// `crisol bench`: runs the typical ERP operations on a fresh database and
/// prints time and query count per step.
pub struct BenchCommand;

impl BenchCommand {
    pub const DATABASE: &'static str = "crisol_bench";
    pub const LINES_PER_ORDER: usize = 10;
    pub const PAGE_SIZE: i64 = 80;

    pub async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        records: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pool = Self::fresh_database(database_url).await?;
        let mut modules: Vec<&dyn Module> = catalog.modules();
        modules.push(&BenchModule);
        let registry = Arc::new(RegistryBuilder::build(&modules, &["bench".to_owned()])?);
        let mut environment = Environment::begin(registry.clone(), &pool).await?;
        SchemaSynchronizer::synchronize(&mut environment).await?;
        environment.commit().await?;
        println!(
            "crisol bench: {records} contacts, {} orders x {} lines\n",
            records / 100,
            Self::LINES_PER_ORDER
        );

        let mut environment = Environment::begin(registry.clone(), &pool).await?;
        let partners: Vec<FieldValues> = (0..records)
            .map(|index| {
                FieldValues::new()
                    .with("name", format!("Contact {index:07}"))
                    .with("email", format!("contact{index}@example.com"))
                    .with("city", if index % 3 == 0 { "Lima" } else { "Arequipa" })
            })
            .collect();
        let started = Self::mark(&environment);
        let created = environment.create("res.partner", partners).await?;
        Self::step(&environment, started, "create contacts (one call)", records).print();
        environment.commit().await?;

        let mut environment = Environment::begin(registry.clone(), &pool).await?;
        let domain = DomainParser::parse_text(
            r#"[["name", "ilike", "contact 00012"], ["city", "=", "Lima"]]"#,
        )?;
        let started = Self::mark(&environment);
        let page = environment
            .search(
                "res.partner",
                &domain,
                &SearchOptions::new().limit(Self::PAGE_SIZE),
            )
            .await?;
        let total = environment.search_count("res.partner", &domain).await?;
        Self::step(
            &environment,
            started,
            &format!("list view: ilike search + count ({total})"),
            page.len(),
        )
        .print();

        let started = Self::mark(&environment);
        let first_page = environment.browse(
            "res.partner",
            created.ids()[..Self::PAGE_SIZE as usize].to_vec(),
        );
        first_page
            .read(&mut environment, &["name", "email", "city", "active"])
            .await?;
        Self::step(
            &environment,
            started,
            "read one page (80 records)",
            Self::PAGE_SIZE as usize,
        )
        .print();

        let tenth = records / 10;
        let started = Self::mark(&environment);
        environment
            .browse("res.partner", created.ids()[..tenth].to_vec())
            .write(&mut environment, FieldValues::new().with("city", "Cusco"))
            .await?;
        Self::step(
            &environment,
            started,
            "write one field on 10% of contacts",
            tenth,
        )
        .print();
        environment.commit().await?;

        let order_count = (records / 100).max(1);
        let orders: Vec<FieldValues> = (0..order_count)
            .map(|index| {
                let lines = (0..Self::LINES_PER_ORDER)
                    .map(|line| {
                        FieldValues::new()
                            .with("name", format!("Product {line}"))
                            .with("quantity", Decimal::from(line as i64 + 1))
                            .with("price_unit", Decimal::new(1999, 2))
                    })
                    .collect();
                FieldValues::new()
                    .with("name", format!("SO{index:06}"))
                    .with("partner_id", created.ids()[index % records])
                    .with("line_ids", Value::Children(lines))
            })
            .collect();
        let mut environment = Environment::begin(registry.clone(), &pool).await?;
        let started = Self::mark(&environment);
        let created_orders = environment.create("bench.order", orders).await?;
        Self::step(
            &environment,
            started,
            "create orders with lines + totals",
            order_count * Self::LINES_PER_ORDER,
        )
        .print();

        let lines = environment
            .search(
                "bench.order.line",
                &DomainParser::parse_text(r#"[["order_id.name", "=like", "SO0000%"]]"#)?,
                &SearchOptions::new(),
            )
            .await?;
        let started = Self::mark(&environment);
        lines
            .write(
                &mut environment,
                FieldValues::new().with("quantity", Decimal::from(5)),
            )
            .await?;
        Self::step(
            &environment,
            started,
            "edit lines: recompute subtotals + totals",
            lines.len(),
        )
        .print();

        let started = Self::mark(&environment);
        created_orders
            .read(&mut environment, &["name", "amount_total", "line_count"])
            .await?;
        Self::step(
            &environment,
            started,
            "read all order totals",
            created_orders.len(),
        )
        .print();
        environment.commit().await?;

        let mut environment = Environment::begin(registry, &pool).await?;
        let started = Self::mark(&environment);
        environment
            .browse("bench.order", created_orders.ids().to_vec())
            .unlink(&mut environment)
            .await?;
        Self::step(
            &environment,
            started,
            "delete all orders (lines cascade)",
            order_count,
        )
        .print();
        environment.commit().await?;
        Ok(())
    }

    async fn fresh_database(database_url: &str) -> Result<PgPool, Box<dyn std::error::Error>> {
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        admin
            .execute(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                Self::DATABASE
            )))
            .await?;
        admin
            .execute(AssertSqlSafe(format!("CREATE DATABASE {}", Self::DATABASE)))
            .await?;
        let (server, _) = database_url
            .rsplit_once('/')
            .ok_or("invalid database url")?;
        Ok(PgPoolOptions::new()
            .max_connections(2)
            .connect(&format!("{server}/{}", Self::DATABASE))
            .await?)
    }

    fn mark(environment: &Environment) -> (Instant, u64) {
        (Instant::now(), environment.query_count())
    }

    fn step(
        environment: &Environment,
        started: (Instant, u64),
        name: &str,
        rows: usize,
    ) -> BenchStep {
        BenchStep {
            name: name.to_owned(),
            rows,
            elapsed: started.0.elapsed(),
            queries: environment.query_count() - started.1,
        }
    }
}
