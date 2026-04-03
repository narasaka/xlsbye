use std::io::Write;

use xlsbye_biff12::record::pivot_tables::{parse_pivot_table, ParsedPivotTable};
use xlsbye_core::error::Result;

pub fn transcode_pivot_table(
    pivot_table_bin: &[u8],
    mut writer: impl Write,
) -> Result<ParsedPivotTable> {
    let parsed = parse_pivot_table(pivot_table_bin)?;
    if parsed.has_pivot_definition {
        writer.write_all(&parsed.raw_payload)?;
    }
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

    #[test]
    fn passes_through_pivot_table_payload() {
        let mut data = Vec::new();
        data.extend_from_slice(&encode_record(0x0800, &[1, 2, 3]));
        data.extend_from_slice(&encode_record(0x0801, &[]));

        let mut out = Vec::new();
        let parsed = transcode_pivot_table(&data, &mut out).expect("pivot should transcode");
        assert!(parsed.has_pivot_definition);
        assert_eq!(out, data);
    }
}
