use std::collections::HashMap;

use crisol_core::{Domain, FieldValues};

use super::FieldAccessLevel;
use crate::OrmError;

/// The fields of one model a user may not see or not write. Fields not
/// listed are editable.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldAccess {
    model: String,
    levels: HashMap<String, FieldAccessLevel>,
}

impl FieldAccess {
    pub fn new(model: &str, levels: HashMap<String, FieldAccessLevel>) -> Self {
        Self {
            model: model.to_owned(),
            levels: levels
                .into_iter()
                .filter(|(_, level)| *level != FieldAccessLevel::Editable)
                .collect(),
        }
    }

    /// Everything editable.
    pub fn unrestricted(model: &str) -> Self {
        Self::new(model, HashMap::new())
    }

    pub fn level(&self, field_name: &str) -> FieldAccessLevel {
        self.levels
            .get(field_name)
            .copied()
            .unwrap_or(FieldAccessLevel::Editable)
    }

    pub fn is_hidden(&self, field_name: &str) -> bool {
        self.level(field_name) == FieldAccessLevel::Hidden
    }

    pub fn is_unrestricted(&self) -> bool {
        self.levels.is_empty()
    }

    /// Restricted fields and their level, sorted by name.
    pub fn restricted(&self) -> Vec<(&str, FieldAccessLevel)> {
        let mut restricted: Vec<(&str, FieldAccessLevel)> = self
            .levels
            .iter()
            .map(|(name, level)| (name.as_str(), *level))
            .collect();
        restricted.sort();
        restricted
    }

    /// Fails on the first value of a hidden or read-only field.
    pub fn ensure_writable(&self, values: &FieldValues) -> Result<(), OrmError> {
        match values
            .field_names()
            .find(|field_name| self.level(field_name) != FieldAccessLevel::Editable)
        {
            Some(field_name) => Err(self.denied(field_name)),
            None => Ok(()),
        }
    }

    /// Fails when a search condition, an order or a grouping uses a hidden field.
    pub fn ensure_searchable(&self, domain: &Domain, order: Option<&str>) -> Result<(), OrmError> {
        for (field_name, _) in self
            .levels
            .iter()
            .filter(|(_, level)| **level == FieldAccessLevel::Hidden)
        {
            let ordered = order.is_some_and(|order| {
                order.split(',').any(|term| {
                    term.split_whitespace()
                        .next()
                        .is_some_and(|ordered_field| ordered_field == field_name)
                })
            });
            if domain.mentions(field_name) || ordered {
                return Err(self.denied(field_name));
            }
        }
        Ok(())
    }

    /// Fails on the first hidden field of the list (groupings, sums).
    pub fn ensure_visible(&self, field_names: &[&str]) -> Result<(), OrmError> {
        match field_names
            .iter()
            .find(|field_name| self.is_hidden(field_name))
        {
            Some(field_name) => Err(self.denied(field_name)),
            None => Ok(()),
        }
    }

    pub fn denied(&self, field_name: &str) -> OrmError {
        OrmError::FieldAccessDenied {
            model: self.model.clone(),
            field: field_name.to_owned(),
        }
    }
}
