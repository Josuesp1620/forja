use std::fmt;
use std::sync::Arc;

use super::{AggregateDefinition, FieldComputer};

/// How a computed field gets its value. There are no implicit cascades:
/// a field depends either on its own record or on one one2many.
#[derive(Clone)]
pub enum FieldComputation {
    /// Stored, recomputed in the same write when a dependency changes.
    SameRecord {
        depends: Vec<String>,
        computer: Arc<dyn FieldComputer>,
    },
    /// Stored, refreshed with one set-based UPDATE when the children change.
    Aggregate(AggregateDefinition),
}

impl fmt::Debug for FieldComputation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FieldComputation::SameRecord { depends, .. } => {
                write!(formatter, "SameRecord(depends: {depends:?})")
            }
            FieldComputation::Aggregate(aggregate) => write!(formatter, "Aggregate({aggregate:?})"),
        }
    }
}

impl PartialEq for FieldComputation {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                FieldComputation::SameRecord {
                    depends: left,
                    computer: left_computer,
                },
                FieldComputation::SameRecord {
                    depends: right,
                    computer: right_computer,
                },
            ) => left == right && Arc::ptr_eq(left_computer, right_computer),
            (FieldComputation::Aggregate(left), FieldComputation::Aggregate(right)) => {
                left == right
            }
            _ => false,
        }
    }
}
