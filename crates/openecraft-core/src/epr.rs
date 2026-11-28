//! Import of the projects of the freeware program *Elektroplanung* (`.epr`): a file
//! becomes a project of its own. The plants are the functions (`=`) of the pages, a
//! sheet is a page, and every symbol of the file becomes a project symbol with its
//! drawing and connection points, so that nothing depends on the library of the old
//! program. `docs/epr-format.md` describes the file format.

mod chunk;
mod convert;
mod file;
mod symbol;

use crate::model::Project;

/// A project read from a file of another program.
#[derive(Clone, Debug, PartialEq)]
pub struct Import {
    pub project: Project,
    /// What the file holds and the project does not: one sentence each, for the user.
    pub left_out: Vec<String>,
}

/// What an import is told to do.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    /// A sheet whose drawing is larger than the drawing area of its page is scaled
    /// down to fit.
    pub fit: bool,
}

/// Whether the bytes are a project of Elektroplanung.
pub fn is_epr(bytes: &[u8]) -> bool {
    chunk::is_epr(bytes)
}

/// The project of an `.epr` file.
pub fn import(bytes: &[u8]) -> Result<Import, String> {
    import_with(bytes, Options::default())
}

pub fn import_with(bytes: &[u8], options: Options) -> Result<Import, String> {
    let root = chunk::read(bytes)?;
    Ok(convert::convert_with(&file::File::read(&root), options))
}

#[cfg(test)]
mod tests;
