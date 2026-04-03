use std::io::Write;

use xlsbye_biff12::record::workbook::parse_workbook;
use xlsbye_core::error::Result;
use xlsbye_core::types::WorkbookMeta;

pub fn transcode_workbook(
    workbook_bin: &[u8],
    writer: impl Write,
    is_xlsm: bool,
) -> Result<WorkbookMeta> {
    let mut workbook_meta = parse_workbook(workbook_bin)?;
    if is_xlsm {
        workbook_meta.has_vba = true;
    }

    xlsbye_xml::workbook::write_workbook(writer, &workbook_meta, is_xlsm)?;
    Ok(workbook_meta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xlsbye_biff12::record::ids::{BRT_BUNDLE_SH, BRT_WB_PROP};

    fn push_wide_string(buf: &mut Vec<u8>, value: &str) {
        let chars = value.encode_utf16().collect::<Vec<_>>();
        buf.extend_from_slice(&(chars.len() as u32).to_le_bytes());
        for ch in chars {
            buf.extend_from_slice(&ch.to_le_bytes());
        }
    }

    fn encode_varint(mut value: u32) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let mut byte = (value & 0x7F) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            out.push(byte);
            if value == 0 {
                break;
            }
        }
        out
    }

    fn encode_record(record_type: u16, payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&encode_varint(u32::from(record_type)));
        out.extend_from_slice(&encode_varint(payload.len() as u32));
        out.extend_from_slice(payload);
        out
    }

    fn workbook_bin_fixture() -> Vec<u8> {
        let wb_prop = encode_record(BRT_WB_PROP.as_u16(), &1u32.to_le_bytes());

        let mut sheet_payload = Vec::new();
        sheet_payload.extend_from_slice(&0u32.to_le_bytes());
        sheet_payload.extend_from_slice(&3u32.to_le_bytes());
        push_wide_string(&mut sheet_payload, "rId3");
        push_wide_string(&mut sheet_payload, "Sheet A");
        let bundle_sh = encode_record(BRT_BUNDLE_SH.as_u16(), &sheet_payload);

        let mut data = Vec::new();
        data.extend_from_slice(&wb_prop);
        data.extend_from_slice(&bundle_sh);
        data
    }

    #[test]
    fn transcodes_workbook_bin_to_workbook_xml() {
        let workbook_bin = workbook_bin_fixture();
        let mut xml = Vec::new();
        let meta = transcode_workbook(&workbook_bin, &mut xml, false).expect("transcode workbook");

        let xml = String::from_utf8(xml).expect("utf-8 workbook xml");
        assert!(xml.contains("<workbook"));
        assert!(xml.contains("<workbookPr date1904=\"true\""));
        assert!(xml.contains("<sheet name=\"Sheet A\" sheetId=\"3\" r:id=\"rId3\""));
        assert_eq!(meta.sheets.len(), 1);
        assert!(!meta.has_vba);
    }

    #[test]
    fn xlsm_mode_sets_vba_flag_and_codename() {
        let workbook_bin = workbook_bin_fixture();
        let mut xml = Vec::new();
        let meta = transcode_workbook(&workbook_bin, &mut xml, true).expect("transcode workbook");

        let xml = String::from_utf8(xml).expect("utf-8 workbook xml");
        assert!(xml.contains("codeName=\"ThisWorkbook\""));
        assert!(meta.has_vba);
    }
}
