//! Forja core: model metadata, values, domains and the module graph.
//! Nothing here touches the database; execution lives in `forja-orm`.

pub mod domain;
pub mod error;
pub mod field;
pub mod model;
pub mod module;
pub mod value;

pub use domain::{Domain, DomainCondition, DomainOperator, DomainParser};
pub use error::ForjaError;
pub use field::{
    AggregateDefinition, AggregateFunction, FieldComputation, FieldComputer, FieldDefinition,
    FieldKind, OnDelete, SelectionOption,
};
pub use model::{ModelDefinition, ModelExtension};
pub use module::{ModuleGraph, ModuleManifest};
pub use value::{FieldValues, Value};
