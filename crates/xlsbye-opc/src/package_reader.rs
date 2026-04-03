use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

use zip::read::ZipArchive;

use xlsbye_core::error::{Result, XlsByeError};

use crate::manifest::Manifest;
use crate::normalize::normalize_part_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagePart {
    pub path: String,
    pub content_type: Option<String>,
}

pub struct PackageReader {
    zip_bytes: Vec<u8>,
}

impl PackageReader {
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let zip_bytes = fs::read(path)?;
        Ok(Self { zip_bytes })
    }

    pub fn from_bytes(zip_bytes: Vec<u8>) -> Self {
        Self { zip_bytes }
    }

    pub fn part_names(&self) -> Result<Vec<String>> {
        let mut archive = self.archive()?;
        let mut names = Vec::with_capacity(archive.len());
        for i in 0..archive.len() {
            let file = archive
                .by_index(i)
                .map_err(|err| XlsByeError::Zip(format!("failed to read entry at index {i}: {err}")))?;
            names.push(normalize_part_path(file.name()));
        }
        Ok(names)
    }

    pub fn read_part(&self, part_name: &str) -> Result<Vec<u8>> {
        let mut archive = self.archive()?;
        let normalized = normalize_part_path(part_name);
        let mut file = archive
            .by_name(&normalized)
            .map_err(|err| XlsByeError::Zip(format!("missing part '{normalized}': {err}")))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    pub fn read_manifest(&self) -> Result<Manifest> {
        let bytes = self.read_part("[Content_Types].xml")?;
        Manifest::from_xml(&bytes)
    }

    pub fn enumerate_parts_with_content_types(&self) -> Result<Vec<PackagePart>> {
        let names = self.part_names()?;
        let manifest = self.read_manifest()?;

        let parts = names
            .into_iter()
            .map(|path| {
                let content_type = if path == "[Content_Types].xml" {
                    None
                } else {
                    manifest.content_type_for_part(&path).map(str::to_string)
                };

                PackagePart { path, content_type }
            })
            .collect();

        Ok(parts)
    }

    fn archive(&self) -> Result<ZipArchive<Cursor<Vec<u8>>>> {
        ZipArchive::new(Cursor::new(self.zip_bytes.clone()))
            .map_err(|err| XlsByeError::Zip(format!("invalid zip archive: {err}")))
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;
    use xlsbye_core::content_types::XLSB_WORKBOOK;

    fn build_test_zip() -> Vec<u8> {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let content_types = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Override PartName="/xl/workbook.bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/>
</Types>"#;

        writer
            .start_file("[Content_Types].xml", options)
            .expect("start [Content_Types].xml");
        writer
            .write_all(content_types)
            .expect("write [Content_Types].xml");

        writer
            .start_file("xl/workbook.bin", options)
            .expect("start workbook");
        writer.write_all(b"workbook-bin").expect("write workbook");

        writer
            .finish()
            .expect("finish zip")
            .into_inner()
    }

    #[test]
    fn enumerates_parts_with_content_types() {
        let reader = PackageReader::from_bytes(build_test_zip());
        let parts = reader
            .enumerate_parts_with_content_types()
            .expect("should enumerate parts");

        assert!(parts.iter().any(|p| p.path == "xl/workbook.bin" && p.content_type.as_deref() == Some(XLSB_WORKBOOK)));
    }

    #[test]
    fn reads_raw_part_bytes() {
        let reader = PackageReader::from_bytes(build_test_zip());
        let bytes = reader.read_part("xl/workbook.bin").expect("part should exist");
        assert_eq!(bytes, b"workbook-bin");
    }
}
