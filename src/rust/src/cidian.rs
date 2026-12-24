//! Parsing input-method dictionaries (SCEL, QCEL, QPYD, BDICT, BCD) with the `cidian` crate, for
//! `import_cidian()` and `read_cidian()`.

use ::cidian as parser;
use extendr_api::{Error, Result};

use crate::worker::JiebaWorker;

fn parse_dictionary(path: &str, format: &str) -> Result<parser::Dictionary> {
    let format: parser::Format = format
        .parse()
        .map_err(|error: parser::ParseFormatError| Error::Other(error.to_string()))?;

    parser::parse_file(path, format).map_err(|error| {
        Error::Other(format!(
            "Failed to parse input-method dictionary `{path}`: {error}"
        ))
    })
}

impl JiebaWorker {
    pub fn import_cidian(&mut self, path: &str, format: &str, tag: Option<&str>) -> Result<()> {
        let entries = parse_dictionary(path, format)?.entries;
        let engine = self.engine_mut();
        for entry in entries {
            engine.add_word(&entry.word, None, tag);
        }

        Ok(())
    }
}

pub fn read_cidian(path: &str, format: &str) -> Result<(Vec<String>, Vec<String>)> {
    Ok(parse_dictionary(path, format)?
        .entries
        .into_iter()
        .map(|entry| (entry.word, entry.code.join(" ")))
        .unzip())
}
