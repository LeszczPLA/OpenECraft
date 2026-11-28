//! The built-in importers as registry entries ([`Importer`]): project files of other
//! programs that are opened as a project of their own. The front ends offer them next
//! to the importers of plugins.

use crate::ext::{Imported, Importer, Registry};
use openecraft_i18n::tr_const;

/// The built-in importers.
pub fn builtin() -> Vec<Importer> {
    let mut reg = Registry::default();
    reg.importer("epr", tr_const!("Elektroplanung project (.epr)"), &["epr"], |bytes| {
        crate::epr::import(bytes).map(|i| Imported { project: i.project, left_out: i.left_out })
    });
    reg.importers
}

#[cfg(test)]
mod tests;
