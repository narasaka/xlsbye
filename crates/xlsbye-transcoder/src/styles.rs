use std::io::Write;

use xlsbye_biff12::record::styles::parse_styles;
use xlsbye_core::error::Result;
use xlsbye_core::types::Stylesheet;

pub fn transcode_styles(styles_bin: &[u8], writer: impl Write) -> Result<Stylesheet> {
    let stylesheet = parse_styles(styles_bin)?;
    xlsbye_xml::styles::write_styles(writer, &stylesheet)?;
    Ok(stylesheet)
}

#[cfg(test)]
mod tests {
    use super::*;

    use xlsbye_biff12::record::ids::{
        BRT_BEGIN_BORDERS, BRT_BEGIN_CELL_STYLE_XFS, BRT_BEGIN_CELL_XFS, BRT_BEGIN_FILLS,
        BRT_BEGIN_FMTS, BRT_BEGIN_FONTS, BRT_BORDER, BRT_END_BORDERS, BRT_END_CELL_STYLE_XFS,
        BRT_END_CELL_XFS, BRT_END_FILLS, BRT_END_FMTS, BRT_END_FONTS, BRT_FILL, BRT_FMT,
        BRT_FONT, BRT_XF,
    };

    fn encode_varint(mut value: u32) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let mut b = (value & 0x7F) as u8;
            value >>= 7;
            if value != 0 {
                b |= 0x80;
            }
            out.push(b);
            if value == 0 {
                break;
            }
        }
        out
    }

    fn push_record(stream: &mut Vec<u8>, record_type: u16, payload: &[u8]) {
        stream.extend_from_slice(&encode_varint(u32::from(record_type)));
        stream.extend_from_slice(&encode_varint(payload.len() as u32));
        stream.extend_from_slice(payload);
    }

    fn encode_wide_string(value: &str) -> Vec<u8> {
        let mut out = Vec::new();
        let utf16: Vec<u16> = value.encode_utf16().collect();
        out.extend_from_slice(&(utf16.len() as u32).to_le_bytes());
        for ch in utf16 {
            out.extend_from_slice(&ch.to_le_bytes());
        }
        out
    }

    fn encode_color(color_type: u8, index: u8, tint: i16, rgba: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        out.push(color_type);
        out.push(index);
        out.extend_from_slice(&tint.to_le_bytes());
        out.extend_from_slice(&u32::from_le_bytes(rgba).to_le_bytes());
        out
    }

    fn make_styles_bin() -> Vec<u8> {
        let mut data = Vec::new();

        push_record(&mut data, BRT_BEGIN_FMTS.as_u16(), &[]);
        let mut fmt = Vec::new();
        fmt.extend_from_slice(&164u16.to_le_bytes());
        fmt.extend_from_slice(&encode_wide_string("yyyy-mm-dd hh:mm:ss"));
        push_record(&mut data, BRT_FMT.as_u16(), &fmt);
        push_record(&mut data, BRT_END_FMTS.as_u16(), &[]);

        push_record(&mut data, BRT_BEGIN_FONTS.as_u16(), &[]);
        let mut font = Vec::new();
        font.extend_from_slice(&220u16.to_le_bytes());
        font.extend_from_slice(&0b0011u16.to_le_bytes());
        font.extend_from_slice(&700u16.to_le_bytes());
        font.extend_from_slice(&0u16.to_le_bytes());
        font.push(1);
        font.push(2);
        font.push(1);
        font.push(0);
        font.extend_from_slice(&encode_color(2, 0, 0, [0x11, 0x22, 0x33, 0xFF]));
        font.push(2);
        font.extend_from_slice(&encode_wide_string("Calibri"));
        push_record(&mut data, BRT_FONT.as_u16(), &font);
        push_record(&mut data, BRT_END_FONTS.as_u16(), &[]);

        push_record(&mut data, BRT_BEGIN_FILLS.as_u16(), &[]);
        let mut fill0 = Vec::new();
        fill0.extend_from_slice(&0u32.to_le_bytes());
        fill0.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
        fill0.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
        push_record(&mut data, BRT_FILL.as_u16(), &fill0);

        let mut fill1 = Vec::new();
        fill1.extend_from_slice(&1u32.to_le_bytes());
        fill1.extend_from_slice(&encode_color(3, 1, 16384, [0, 0, 0, 0]));
        fill1.extend_from_slice(&encode_color(1, 64, 0, [0, 0, 0, 0]));
        push_record(&mut data, BRT_FILL.as_u16(), &fill1);
        push_record(&mut data, BRT_END_FILLS.as_u16(), &[]);

        push_record(&mut data, BRT_BEGIN_BORDERS.as_u16(), &[]);
        let mut border = Vec::new();
        border.push(0);
        for _ in 0..5 {
            border.push(1);
            border.push(0);
            border.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
        }
        push_record(&mut data, BRT_BORDER.as_u16(), &border);
        push_record(&mut data, BRT_END_BORDERS.as_u16(), &[]);

        push_record(&mut data, BRT_BEGIN_CELL_STYLE_XFS.as_u16(), &[]);
        let mut style_xf = Vec::new();
        style_xf.extend_from_slice(&u16::MAX.to_le_bytes());
        style_xf.extend_from_slice(&0u16.to_le_bytes());
        style_xf.extend_from_slice(&0u16.to_le_bytes());
        style_xf.extend_from_slice(&0u16.to_le_bytes());
        style_xf.extend_from_slice(&0u16.to_le_bytes());
        style_xf.push(0);
        style_xf.push(0);
        style_xf.push(0);
        style_xf.push(0);
        style_xf.push(0);
        style_xf.push(0);
        push_record(&mut data, BRT_XF.as_u16(), &style_xf);
        push_record(&mut data, BRT_END_CELL_STYLE_XFS.as_u16(), &[]);

        push_record(&mut data, BRT_BEGIN_CELL_XFS.as_u16(), &[]);
        let mut cell_xf = Vec::new();
        cell_xf.extend_from_slice(&0u16.to_le_bytes());
        cell_xf.extend_from_slice(&164u16.to_le_bytes());
        cell_xf.extend_from_slice(&0u16.to_le_bytes());
        cell_xf.extend_from_slice(&1u16.to_le_bytes());
        cell_xf.extend_from_slice(&0u16.to_le_bytes());
        cell_xf.push(0);
        cell_xf.push(0);
        cell_xf.push(0b0000_0010);
        cell_xf.push(0);
        cell_xf.push(0b0001_1111);
        cell_xf.push(0);
        push_record(&mut data, BRT_XF.as_u16(), &cell_xf);
        push_record(&mut data, BRT_END_CELL_XFS.as_u16(), &[]);

        data
    }

    #[test]
    fn styles_bin_to_styles_xml_roundtrip() {
        let styles_bin = make_styles_bin();
        let mut xml_out = Vec::new();

        let stylesheet = transcode_styles(&styles_bin, &mut xml_out).expect("transcode styles");
        let xml = String::from_utf8(xml_out).expect("utf8 xml");

        assert_eq!(stylesheet.num_fmts.len(), 1);
        assert_eq!(stylesheet.fonts.len(), 1);
        assert_eq!(stylesheet.fills.len(), 2);
        assert_eq!(stylesheet.borders.len(), 1);
        assert_eq!(stylesheet.cell_style_xfs.len(), 1);
        assert_eq!(stylesheet.cell_xfs.len(), 1);

        assert!(xml.contains("<styleSheet"));
        assert!(xml.contains("<numFmt numFmtId=\"164\" formatCode=\"yyyy-mm-dd hh:mm:ss\""));
        assert!(xml.contains("<font>"));
        assert!(xml.contains("<fills count=\"2\""));
        assert!(xml.contains("<borders count=\"1\""));
        assert!(xml.contains("<cellXfs count=\"1\""));
    }
}
