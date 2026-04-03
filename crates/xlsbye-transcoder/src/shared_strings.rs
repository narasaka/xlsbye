use std::io::Write;

use xlsbye_biff12::record::shared_strings::parse_shared_strings;
use xlsbye_core::error::{Result, XlsByeError};

pub fn transcode_shared_strings(sst_bin: &[u8], writer: impl Write) -> Result<()> {
    let (sst, total_ref_count) = parse_shared_strings(sst_bin)?;
    let unique_count = u32::try_from(sst.len()).map_err(|_| {
        XlsByeError::Biff12("shared string unique count exceeds u32 range".to_string())
    })?;
    xlsbye_xml::shared_strings::write_shared_strings(writer, &sst, total_ref_count, unique_count)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xlsbye_biff12::record::ids::{BRT_BEGIN_SST, BRT_END_SST, BRT_SST_ITEM};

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
        for code_unit in utf16 {
            out.extend_from_slice(&code_unit.to_le_bytes());
        }
        out
    }

    #[test]
    fn transcodes_shared_strings_bin_to_xml() {
        let mut begin_payload = Vec::new();
        begin_payload.extend_from_slice(&2u32.to_le_bytes());
        begin_payload.extend_from_slice(&2u32.to_le_bytes());

        let mut plain_item = vec![0u8];
        plain_item.extend_from_slice(&encode_wide_string("plain"));

        let mut rich_item = vec![0x01u8];
        rich_item.extend_from_slice(&encode_wide_string("ABCD"));
        rich_item.extend_from_slice(&2u32.to_le_bytes());
        rich_item.extend_from_slice(&0u16.to_le_bytes());
        rich_item.extend_from_slice(&1u16.to_le_bytes());
        rich_item.extend_from_slice(&2u16.to_le_bytes());
        rich_item.extend_from_slice(&5u16.to_le_bytes());

        let mut data = Vec::new();
        data.extend_from_slice(&encode_record(BRT_BEGIN_SST.as_u16(), &begin_payload));
        data.extend_from_slice(&encode_record(BRT_SST_ITEM.as_u16(), &plain_item));
        data.extend_from_slice(&encode_record(BRT_SST_ITEM.as_u16(), &rich_item));
        data.extend_from_slice(&encode_record(BRT_END_SST.as_u16(), &[]));

        let mut xml = Vec::new();
        transcode_shared_strings(&data, &mut xml).expect("transcode should succeed");

        let xml = String::from_utf8(xml).expect("xml should be valid utf-8");
        assert!(xml.contains("<sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" count=\"2\" uniqueCount=\"2\">"));
        assert!(xml.contains("<si>"));
        assert!(xml.contains("<t>plain</t>"));
        assert!(xml.contains("<rPr>"));
        assert!(xml.contains("<rFont val=\"font1\"/>"));
        assert!(xml.contains("<rFont val=\"font5\"/>"));
        assert!(xml.contains("<t>AB</t>"));
        assert!(xml.contains("<t>CD</t>"));
    }
}
