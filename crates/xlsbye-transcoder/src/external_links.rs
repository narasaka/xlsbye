use std::io::Write;

use xlsbye_biff12::record::external_links::parse_external_link;
use xlsbye_core::error::Result;
use xlsbye_core::types::ParsedExternalLink;

pub fn transcode_external_link(
    external_link_bin: &[u8],
    writer: impl Write,
) -> Result<ParsedExternalLink> {
    let parsed = parse_external_link(external_link_bin)?;
    xlsbye_xml::external_links::write_external_link(writer, &parsed)?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xlsbye_biff12::record::ids::{BRT_BEGIN_EXTERN_SHEET, BRT_BEGIN_SUP_BOOK};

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

    fn encode_wide_string(value: &str) -> Vec<u8> {
        let utf16 = value.encode_utf16().collect::<Vec<_>>();
        let mut out = Vec::new();
        out.extend_from_slice(&(utf16.len() as u32).to_le_bytes());
        for unit in utf16 {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        out
    }

    #[test]
    fn transcodes_external_link_bin_to_xml() {
        let mut sup_book = vec![0u8, 0u8];
        sup_book.extend_from_slice(&encode_wide_string("rId3"));

        let mut extern_sheet = vec![0u8, 0u8, 0u8, 0u8];
        extern_sheet.extend_from_slice(&encode_wide_string("LinkedSheet"));

        let mut data = Vec::new();
        data.extend_from_slice(&encode_record(BRT_BEGIN_SUP_BOOK.as_u16(), &sup_book));
        data.extend_from_slice(&encode_record(
            BRT_BEGIN_EXTERN_SHEET.as_u16(),
            &extern_sheet,
        ));

        let mut xml = Vec::new();
        let parsed = transcode_external_link(&data, &mut xml).expect("external link should transcode");
        let xml = String::from_utf8(xml).expect("utf-8 xml");

        assert_eq!(parsed.rel_id.as_deref(), Some("rId3"));
        assert!(xml.contains("<externalBook r:id=\"rId3\">"));
        assert!(xml.contains("<sheetName val=\"LinkedSheet\"/>"));
    }
}
