use std::path::Path;

use xlsbye_biff12::record::workbook::parse_workbook;
use xlsbye_core::content_types::VBA_PROJECT_CT;
use xlsbye_core::error::Result;
use xlsbye_core::types::{OutputFormat, SheetType, WorkbookMeta};
use xlsbye_opc::package_reader::PackageReader;

const VBA_PROJECT_PART: &str = "xl/vbaProject.bin";
const WORKBOOK_PART: &str = "xl/workbook.bin";

pub fn detect_output_format(package: &PackageReader) -> Result<OutputFormat> {
    if has_vba_part(package)? || has_vba_content_type(package)? {
        return Ok(OutputFormat::Xlsm);
    }

    let workbook_bin = package.read_part(WORKBOOK_PART)?;
    let workbook_meta = parse_workbook(&workbook_bin)?;
    Ok(output_from_workbook_meta(&workbook_meta))
}

pub fn detect_output_format_from_path(path: &Path) -> Result<OutputFormat> {
    let package = PackageReader::from_path(path)?;
    detect_output_format(&package)
}

fn has_vba_part(package: &PackageReader) -> Result<bool> {
    let part_names = package.part_names()?;
    Ok(part_names
        .iter()
        .any(|name| name.eq_ignore_ascii_case(VBA_PROJECT_PART)))
}

fn has_vba_content_type(package: &PackageReader) -> Result<bool> {
    let manifest = package.read_manifest()?;

    if manifest
        .content_type_for_part(VBA_PROJECT_PART)
        .is_some_and(|content_type| content_type == VBA_PROJECT_CT)
    {
        return Ok(true);
    }

    Ok(manifest.defaults().values().any(|ct| ct == VBA_PROJECT_CT)
        || manifest.overrides().values().any(|ct| ct == VBA_PROJECT_CT))
}

fn output_from_workbook_meta(workbook_meta: &WorkbookMeta) -> OutputFormat {
    if workbook_meta.has_vba
        || workbook_meta
            .sheets
            .iter()
            .any(|sheet| sheet.sheet_type == SheetType::Macrosheet)
    {
        OutputFormat::Xlsm
    } else {
        OutputFormat::Xlsx
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use xlsbye_core::content_types::{VBA_PROJECT_CT, XLSB_WORKBOOK};
    use xlsbye_core::types::{SheetMeta, SheetVisibility};
    use xlsbye_opc::package_reader::PackageReader;

    use super::*;

    #[derive(Debug)]
    struct ZipEntry<'a> {
        name: &'a str,
        bytes: &'a [u8],
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                if crc & 1 != 0 {
                    crc = (crc >> 1) ^ 0xEDB8_8320;
                } else {
                    crc >>= 1;
                }
            }
        }
        !crc
    }

    fn push_u16(buf: &mut Vec<u8>, value: u16) {
        buf.extend_from_slice(&value.to_le_bytes());
    }

    fn push_u32(buf: &mut Vec<u8>, value: u32) {
        buf.extend_from_slice(&value.to_le_bytes());
    }

    fn build_zip(entries: &[ZipEntry<'_>]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();

        for entry in entries {
            let local_header_offset = out.len() as u32;
            let name_bytes = entry.name.as_bytes();
            let content = entry.bytes;
            let crc = crc32(content);
            let size = content.len() as u32;

            push_u32(&mut out, 0x0403_4B50);
            push_u16(&mut out, 20);
            push_u16(&mut out, 0);
            push_u16(&mut out, 0);
            push_u16(&mut out, 0);
            push_u16(&mut out, 0);
            push_u32(&mut out, crc);
            push_u32(&mut out, size);
            push_u32(&mut out, size);
            push_u16(&mut out, name_bytes.len() as u16);
            push_u16(&mut out, 0);
            out.write_all(name_bytes).expect("write local filename");
            out.write_all(content).expect("write local content");

            push_u32(&mut central, 0x0201_4B50);
            push_u16(&mut central, 20);
            push_u16(&mut central, 20);
            push_u16(&mut central, 0);
            push_u16(&mut central, 0);
            push_u16(&mut central, 0);
            push_u16(&mut central, 0);
            push_u32(&mut central, crc);
            push_u32(&mut central, size);
            push_u32(&mut central, size);
            push_u16(&mut central, name_bytes.len() as u16);
            push_u16(&mut central, 0);
            push_u16(&mut central, 0);
            push_u16(&mut central, 0);
            push_u16(&mut central, 0);
            push_u32(&mut central, 0);
            push_u32(&mut central, local_header_offset);
            central
                .write_all(name_bytes)
                .expect("write central filename");
        }

        let central_offset = out.len() as u32;
        let central_size = central.len() as u32;
        out.extend_from_slice(&central);

        push_u32(&mut out, 0x0605_4B50);
        push_u16(&mut out, 0);
        push_u16(&mut out, 0);
        push_u16(&mut out, entries.len() as u16);
        push_u16(&mut out, entries.len() as u16);
        push_u32(&mut out, central_size);
        push_u32(&mut out, central_offset);
        push_u16(&mut out, 0);

        out
    }

    fn make_package(content_types: &str, include_vba_part: bool) -> PackageReader {
        let mut entries = vec![
            ZipEntry {
                name: "[Content_Types].xml",
                bytes: content_types.as_bytes(),
            },
            ZipEntry {
                name: "xl/workbook.bin",
                bytes: &[],
            },
        ];

        if include_vba_part {
            entries.push(ZipEntry {
                name: "xl/vbaProject.bin",
                bytes: b"vba",
            });
        }

        PackageReader::from_bytes(build_zip(&entries))
    }

    #[test]
    fn detects_xlsx_without_vba() {
        let content_types = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Override PartName="/xl/workbook.bin" ContentType="{XLSB_WORKBOOK}"/>
</Types>"#
        );
        let package = make_package(&content_types, false);

        let format = detect_output_format(&package).expect("detect output format");
        assert_eq!(format, OutputFormat::Xlsx);
    }

    #[test]
    fn detects_xlsm_when_vba_part_exists() {
        let content_types = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Override PartName="/xl/workbook.bin" ContentType="{XLSB_WORKBOOK}"/>
  <Override PartName="/xl/vbaProject.bin" ContentType="{VBA_PROJECT_CT}"/>
</Types>"#
        );
        let package = make_package(&content_types, true);

        let format = detect_output_format(&package).expect("detect output format");
        assert_eq!(format, OutputFormat::Xlsm);
    }

    #[test]
    fn detects_xlsm_when_vba_content_type_is_present() {
        let content_types = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Override PartName="/xl/workbook.bin" ContentType="{XLSB_WORKBOOK}"/>
  <Override PartName="/xl/custom.bin" ContentType="{VBA_PROJECT_CT}"/>
</Types>"#
        );
        let package = make_package(&content_types, false);

        let format = detect_output_format(&package).expect("detect output format");
        assert_eq!(format, OutputFormat::Xlsm);
    }

    #[test]
    fn macro_sheet_metadata_forces_xlsm() {
        let workbook_meta = WorkbookMeta {
            sheets: vec![SheetMeta {
                name: "Macro1".to_string(),
                sheet_id: 1,
                rel_id: "rId1".to_string(),
                state: SheetVisibility::Visible,
                sheet_type: SheetType::Macrosheet,
            }],
            formula_sheet_names: vec!["Macro1".to_string()],
            defined_names: Vec::new(),
            has_vba: false,
            date1904: false,
        };

        assert_eq!(output_from_workbook_meta(&workbook_meta), OutputFormat::Xlsm);
    }
}
