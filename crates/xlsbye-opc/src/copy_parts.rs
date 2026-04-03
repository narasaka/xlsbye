use std::io::{Seek, Write};

use xlsbye_core::content_types::{categorize_content_type, PartCategory};
use xlsbye_core::error::Result;

use crate::manifest::Manifest;
use crate::package_reader::PackageReader;
use crate::package_writer::PackageWriter;

pub struct PartCopier;

impl PartCopier {
    pub fn copy_pass_through_parts<W: Write + Seek>(
        reader: &PackageReader,
        writer: &mut PackageWriter<W>,
        manifest: &Manifest,
    ) -> Result<Vec<String>> {
        let mut copied = Vec::new();

        for part_name in reader.part_names()? {
            if part_name == "[Content_Types].xml" || part_name.ends_with(".rels") {
                continue;
            }

            let Some(content_type) = manifest.content_type_for_part(&part_name) else {
                continue;
            };

            let category = categorize_content_type(content_type);
            if matches!(category, PartCategory::XmlPassThrough | PartCategory::BinaryPassThrough) {
                let bytes = reader.read_part(&part_name)?;
                writer.write_part(&part_name, &bytes)?;
                copied.push(part_name);
            }
        }

        Ok(copied)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read, Write};

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::*;
    use crate::manifest::Manifest;

    fn build_source_zip() -> Vec<u8> {
        let cursor = Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(cursor);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let content_types = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
  <Override PartName="/xl/worksheets/sheet1.bin" ContentType="application/vnd.ms-excel.worksheet"/>
</Types>"#;

        writer
            .start_file("[Content_Types].xml", options)
            .expect("start [Content_Types]");
        writer
            .write_all(content_types)
            .expect("write [Content_Types]");

        writer
            .start_file("xl/media/image1.png", options)
            .expect("start image");
        writer.write_all(&[1, 2, 3, 4]).expect("write image");

        writer
            .start_file("xl/theme/theme1.xml", options)
            .expect("start theme");
        writer
            .write_all(b"<a:theme/>")
            .expect("write theme");

        writer
            .start_file("xl/worksheets/sheet1.bin", options)
            .expect("start sheet");
        writer
            .write_all(b"binary-sheet")
            .expect("write sheet");

        writer.finish().expect("finish").into_inner()
    }

    #[test]
    fn copies_only_pass_through_parts_verbatim() {
        let source = build_source_zip();
        let reader = PackageReader::from_bytes(source);
        let manifest = reader.read_manifest().expect("manifest should parse");

        let mut writer = PackageWriter::new(Cursor::new(Vec::new()));
        let copied = PartCopier::copy_pass_through_parts(&reader, &mut writer, &manifest)
            .expect("copy should succeed");
        let out = writer.finish().expect("finish output").into_inner();

        assert!(copied.iter().any(|p| p == "xl/media/image1.png"));
        assert!(copied.iter().any(|p| p == "xl/theme/theme1.xml"));
        assert!(!copied.iter().any(|p| p == "xl/worksheets/sheet1.bin"));

        let mut archive = ZipArchive::new(Cursor::new(out)).expect("zip should open");
        let mut image = archive.by_name("xl/media/image1.png").expect("image copied");
        let mut image_bytes = Vec::new();
        image.read_to_end(&mut image_bytes).expect("read image");
        assert_eq!(image_bytes, vec![1, 2, 3, 4]);
    }

    #[test]
    fn skips_non_mapped_parts() {
        let manifest = Manifest::new();

        let source = build_source_zip();
        let reader = PackageReader::from_bytes(source);
        let mut writer = PackageWriter::new(Cursor::new(Vec::new()));
        let copied = PartCopier::copy_pass_through_parts(&reader, &mut writer, &manifest)
            .expect("copy should succeed");

        assert!(copied.is_empty());
    }
}
