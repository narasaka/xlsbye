use std::io::{Seek, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use xlsbye_core::error::{Result, XlsByeError};

use crate::normalize::normalize_part_path;

pub struct PackageWriter<W: Write + Seek> {
    zip: ZipWriter<W>,
    options: SimpleFileOptions,
}

impl<W: Write + Seek> PackageWriter<W> {
    pub fn new(writer: W) -> Self {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(DateTime::default());

        Self {
            zip: ZipWriter::new(writer),
            options,
        }
    }

    pub fn write_part(&mut self, part_name: &str, bytes: &[u8]) -> Result<()> {
        let normalized = normalize_part_path(part_name);
        self.zip
            .start_file(normalized, self.options)
            .map_err(|err| XlsByeError::Zip(format!("failed to start zip entry: {err}")))?;
        self.zip
            .write_all(bytes)
            .map_err(|err| XlsByeError::Zip(format!("failed to write zip entry: {err}")))
    }

    pub fn finish(self) -> Result<W> {
        self.zip
            .finish()
            .map_err(|err| XlsByeError::Zip(format!("failed to finish zip: {err}")))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use zip::read::ZipArchive;

    use super::*;

    #[test]
    fn writes_entries_to_zip() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = PackageWriter::new(cursor);
        writer
            .write_part("xl/workbook.xml", b"<workbook/>")
            .expect("write should succeed");
        let bytes = writer.finish().expect("finish should succeed").into_inner();

        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("zip should open");
        let file = archive
            .by_name("xl/workbook.xml")
            .expect("entry should exist");
        assert_eq!(file.compression(), CompressionMethod::Deflated);
    }

    #[test]
    fn normalizes_part_path_when_writing() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = PackageWriter::new(cursor);
        writer
            .write_part("\\xl\\styles.xml", b"<styleSheet/>")
            .expect("write should succeed");
        let bytes = writer.finish().expect("finish should succeed").into_inner();

        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("zip should open");
        let _ = archive
            .by_name("xl/styles.xml")
            .expect("normalized entry should exist");
    }
}
