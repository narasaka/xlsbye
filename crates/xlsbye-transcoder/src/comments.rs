use std::io::Write;

use xlsbye_biff12::record::comments::parse_comments;
use xlsbye_core::error::Result;
use xlsbye_core::types::ParsedComments;

pub fn transcode_comments(comments_bin: &[u8], writer: impl Write) -> Result<ParsedComments> {
    let parsed = parse_comments(comments_bin)?;
    xlsbye_xml::comments::write_comments(writer, &parsed)?;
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
    fn transcodes_comments_bin_to_comments_xml() {
        let mut comment = Vec::new();
        comment.extend_from_slice(&0u32.to_le_bytes());
        comment.extend_from_slice(&0u32.to_le_bytes());
        comment.extend_from_slice(&0u32.to_le_bytes());
        comment.extend_from_slice(&0u32.to_le_bytes());
        comment.extend_from_slice(&0u32.to_le_bytes());
        comment.extend_from_slice(&encode_wide_string("Comment text"));

        let mut data = Vec::new();
        data.extend_from_slice(&encode_record(0x0279, &encode_wide_string("Author Name")));
        data.extend_from_slice(&encode_record(0x0276, &comment));

        let mut xml = Vec::new();
        let parsed = transcode_comments(&data, &mut xml).expect("comments should transcode");
        let xml = String::from_utf8(xml).expect("utf-8 xml");

        assert_eq!(parsed.authors.len(), 1);
        assert_eq!(parsed.comments.len(), 1);
        assert!(xml.contains("<comments "));
        assert!(xml.contains("<author>Author Name</author>"));
        assert!(xml.contains("<comment ref=\"A1\" authorId=\"0\">"));
        assert!(xml.contains("Comment text"));
    }
}
