use std::io::Write;

use xlsbye_biff12::record::worksheet::parse_worksheet;
use xlsbye_core::error::Result;
use xlsbye_xml::worksheet::{write_worksheet, SheetData, SheetRow};

pub fn transcode_worksheet(
    sheet_bin: &[u8],
    writer: impl Write,
    sheets: &[String],
    names: &[(String, String)],
) -> Result<()> {
    let parsed = parse_worksheet(sheet_bin, sheets, names)?;
    let sheet_data = SheetData {
        dimension: parsed.dimension,
        columns: parsed.columns,
        rows: parsed
            .rows
            .into_iter()
            .map(|row| SheetRow {
                info: row.info,
                cells: row.cells,
            })
            .collect(),
        merge_cells: parsed.merge_cells.into(),
    };

    let _hyperlinks = parsed.hyperlinks;
    write_worksheet(writer, &sheet_data)?;
    Ok(())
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
    fn transcodes_sheet_bin_to_sheet_xml() {
        let mut sheet_bin = Vec::new();

        let mut dim = Vec::new();
        dim.extend_from_slice(&0u32.to_le_bytes());
        dim.extend_from_slice(&0u32.to_le_bytes());
        dim.extend_from_slice(&0u32.to_le_bytes());
        dim.extend_from_slice(&1u32.to_le_bytes());
        sheet_bin.extend_from_slice(&encode_record(0x0094, &dim));

        let mut row = Vec::new();
        row.extend_from_slice(&0u32.to_le_bytes());
        row.extend_from_slice(&3u32.to_le_bytes());
        row.extend_from_slice(&300u16.to_le_bytes());
        row.extend_from_slice(&0x0010u16.to_le_bytes());
        sheet_bin.extend_from_slice(&encode_record(0x0000, &row));

        let mut num_cell = Vec::new();
        num_cell.extend_from_slice(&0u32.to_le_bytes());
        num_cell.extend_from_slice(&1u32.to_le_bytes());
        num_cell.extend_from_slice(&42.5f64.to_le_bytes());
        sheet_bin.extend_from_slice(&encode_record(0x0005, &num_cell));

        let mut bool_cell = Vec::new();
        bool_cell.extend_from_slice(&1u32.to_le_bytes());
        bool_cell.extend_from_slice(&2u32.to_le_bytes());
        bool_cell.push(1);
        sheet_bin.extend_from_slice(&encode_record(0x0004, &bool_cell));

        let mut merge = Vec::new();
        merge.extend_from_slice(&0u32.to_le_bytes());
        merge.extend_from_slice(&0u32.to_le_bytes());
        merge.extend_from_slice(&0u32.to_le_bytes());
        merge.extend_from_slice(&1u32.to_le_bytes());
        sheet_bin.extend_from_slice(&encode_record(0x00B0, &merge));

        let mut out = Vec::new();
        transcode_worksheet(&sheet_bin, &mut out, &[], &[]).expect("worksheet should transcode");
        let xml = String::from_utf8(out).expect("utf8");

        assert!(xml.contains("<dimension ref=\"A1:B1\"/>"));
        assert!(xml.contains("<row r=\"1\" ht=\"15\" customHeight=\"1\" s=\"3\" customFormat=\"1\">"));
        assert!(xml.contains("<c r=\"A1\" s=\"1\">"));
        assert!(xml.contains("<v>42.5</v>"));
        assert!(xml.contains("<c r=\"B1\" s=\"2\" t=\"b\">"));
        assert!(xml.contains("<mergeCell ref=\"A1:B1\"/>"));
    }
}
