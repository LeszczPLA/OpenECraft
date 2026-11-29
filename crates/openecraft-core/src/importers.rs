//! The built-in importers as registry entries ([`Importer`]): project files of other
//! programs that are opened as a project of their own. The front ends offer them next
//! to the importers of plugins.

use crate::ext::{Imported, Importer, Registry};
use crate::params::{optional, Kind, Param};
use openecraft_i18n::tr_const;

const FIT: Param = optional("fit", Kind::Bool, tr_const!("Scale sheets whose drawing is larger than the drawing area of the page down to fit"));

/// The built-in importers.
pub fn builtin() -> Vec<Importer> {
    let mut reg = Registry::default();
    reg.importer_with("epr", tr_const!("Elektroplanung project (.epr)"), &["epr"], vec![FIT], |bytes, a| {
        let options = crate::epr::Options { fit: a.flag("fit") };
        crate::epr::import_with(bytes, options).map(|i| Imported { project: i.project, left_out: i.left_out })
    })
    .notes(crate::epr::notes);
    reg.importers
}

#[cfg(test)]
mod tests;
