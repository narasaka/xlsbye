use std::io::Write;

use xlsbye_biff12::record::tables::parse_table;
use xlsbye_core::error::Result;
use xlsbye_core::types::ParsedTable;

pub fn transcode_table(table_bin: &[u8], writer: impl Write) -> Result<ParsedTable> {
    let parsed = parse_table(table_bin)?;
    xlsbye_xml::tables::write_table(writer, &parsed)?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn transcodes_table_bin_to_table_xml() {
        let mut begin = Vec::new();
        begin.extend_from_slice(&0u32.to_le_bytes());
        begin.extend_from_slice(&4u32.to_le_bytes());
        begin.extend_from_slice(&0u32.to_le_bytes());
        begin.extend_from_slice(&1u32.to_le_bytes());
        begin.extend_from_slice(&9u32.to_le_bytes());
        begin.extend_from_slice(&1u32.to_le_bytes());
        begin.extend_from_slice(&0u32.to_le_bytes());
        begin.extend_from_slice(&encode_wide_string("Table9"));
        begin.extend_from_slice(&encode_wide_string("Table9"));

        let mut col = Vec::new();
        col.extend_from_slice(&1u32.to_le_bytes());
        col.extend_from_slice(&encode_wide_string("Header1"));

        let mut data = Vec::new();
        data.extend_from_slice(&encode_record(0x0191, &begin));
        data.extend_from_slice(&encode_record(0x00A1, &[]));
        data.extend_from_slice(&encode_record(0x019B, &col));
        data.extend_from_slice(&encode_record(0x0192, &[]));

        let mut xml = Vec::new();
        let parsed = transcode_table(&data, &mut xml).expect("table should transcode");
        let xml = String::from_utf8(xml).expect("utf-8 xml");

        assert_eq!(parsed.id, 9);
        assert!(xml.contains("<table "));
        assert!(xml.contains("ref=\"A1:B5\""));
        assert!(xml.contains("<autoFilter ref=\"A1:B5\"/>"));
        assert!(xml.contains("<tableColumn id=\"1\" name=\"Header1\"/>"));
    }
}
