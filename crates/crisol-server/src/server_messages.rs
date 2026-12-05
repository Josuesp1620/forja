use crisol_loader::CodeTerm;

use crate::serialization::ValueLabeler;

/// The server messages that are not data, exported as `code:` entries of
/// the `base` translations.
pub struct ServerMessages;

impl ServerMessages {
    pub const ALL: [CodeTerm; 3] = [ValueLabeler::EMPTY, ValueLabeler::YES, ValueLabeler::NO];
}
