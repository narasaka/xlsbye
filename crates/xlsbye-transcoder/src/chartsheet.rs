use std::io::Write;

use xlsbye_biff12::record::chartsheet::parse_chartsheet;
use xlsbye_core::error::Result;
use xlsbye_core::types::ParsedChartsheet;

pub fn transcode_chartsheet(chartsheet_bin: &[u8], writer: impl Write) -> Result<ParsedChartsheet> {
    let parsed = parse_chartsheet(chartsheet_bin)?;
    xlsbye_xml::chartsheet::write_chartsheet(writer, &parsed)?;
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
    fn transcodes_chartsheet_bin_to_xml() {
        let mut payload = Vec::new();
        payload.extend_from_slice(&0u32.to_le_bytes());
        payload.extend_from_slice(&encode_wide_string("rId1"));

        let data = encode_record(0x2000, &payload);

        let mut xml = Vec::new();
        let parsed = transcode_chartsheet(&data, &mut xml).expect("chartsheet should transcode");
        let xml = String::from_utf8(xml).expect("utf-8 xml");

        assert_eq!(parsed.drawing_rel_id.as_deref(), Some("rId1"));
        assert!(xml.contains("<chartsheet "));
        assert!(xml.contains("<drawing r:id=\"rId1\"/>"));
    }
}
