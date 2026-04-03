use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};
use quick_xml::{Reader, Writer};
use xlsbye_core::error::{Result, XlsByeError};
use xlsbye_core::rels::{Relationship, TargetMode};
use xlsbye_core::xml_names::PACKAGE_RELS_NS;

use crate::normalize::{rewrite_relationship_target, rewrite_relationships_part_name};

pub struct RelationshipsParser;

impl RelationshipsParser {
    pub fn from_xml(xml: &[u8]) -> Result<Vec<Relationship>> {
        let mut reader = Reader::from_reader(xml);
        reader.config_mut().trim_text(true);
        let mut buf = Vec::new();
        let mut relationships = Vec::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.name().as_ref() == b"Relationship" => {
                    let mut id = None;
                    let mut rel_type = None;
                    let mut target = None;
                    let mut target_mode = TargetMode::Internal;

                    for attr in e.attributes() {
                        let attr = attr.map_err(|err| {
                            XlsByeError::Xml(format!("invalid Relationship attribute: {err}"))
                        })?;
                        match attr.key.as_ref() {
                            b"Id" => {
                                id = Some(
                                    attr.decode_and_unescape_value(reader.decoder())
                                        .map_err(|err| {
                                            XlsByeError::Xml(format!("invalid Relationship Id: {err}"))
                                        })?
                                        .to_string(),
                                )
                            }
                            b"Type" => {
                                rel_type = Some(
                                    attr.decode_and_unescape_value(reader.decoder())
                                        .map_err(|err| {
                                            XlsByeError::Xml(format!(
                                                "invalid Relationship Type: {err}"
                                            ))
                                        })?
                                        .to_string(),
                                )
                            }
                            b"Target" => {
                                target = Some(
                                    attr.decode_and_unescape_value(reader.decoder())
                                        .map_err(|err| {
                                            XlsByeError::Xml(format!(
                                                "invalid Relationship Target: {err}"
                                            ))
                                        })?
                                        .to_string(),
                                )
                            }
                            b"TargetMode" => {
                                let mode = attr
                                    .decode_and_unescape_value(reader.decoder())
                                    .map_err(|err| {
                                        XlsByeError::Xml(format!(
                                            "invalid Relationship TargetMode: {err}"
                                        ))
                                    })?;
                                if mode.as_ref() == "External" {
                                    target_mode = TargetMode::External;
                                }
                            }
                            _ => {}
                        }
                    }

                    relationships.push(Relationship {
                        id: id.ok_or_else(|| {
                            XlsByeError::Xml("Relationship missing Id".to_string())
                        })?,
                        rel_type: rel_type.ok_or_else(|| {
                            XlsByeError::Xml("Relationship missing Type".to_string())
                        })?,
                        target: target.ok_or_else(|| {
                            XlsByeError::Xml("Relationship missing Target".to_string())
                        })?,
                        target_mode,
                    });
                }
                Ok(Event::Eof) => break,
                Err(err) => return Err(XlsByeError::Xml(format!("rels parse error: {err}"))),
                _ => {}
            }
            buf.clear();
        }

        Ok(relationships)
    }

    pub fn to_xml(relationships: &[Relationship]) -> Result<Vec<u8>> {
        let mut writer = Writer::new(Vec::new());

        writer
            .write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), Some("yes"))))
            .map_err(|err| XlsByeError::Xml(format!("rels write error: {err}")))?;

        let mut root = BytesStart::new("Relationships");
        root.push_attribute(("xmlns", PACKAGE_RELS_NS));
        writer
            .write_event(Event::Start(root))
            .map_err(|err| XlsByeError::Xml(format!("rels write error: {err}")))?;

        for rel in relationships {
            let mut elem = BytesStart::new("Relationship");
            let rewritten_target = rewrite_relationship_target(&rel.target, rel.target_mode);

            elem.push_attribute(("Id", rel.id.as_str()));
            elem.push_attribute(("Type", rel.rel_type.as_str()));
            elem.push_attribute(("Target", rewritten_target.as_str()));
            if rel.target_mode == TargetMode::External {
                elem.push_attribute(("TargetMode", "External"));
            }

            writer
                .write_event(Event::Empty(elem))
                .map_err(|err| XlsByeError::Xml(format!("rels write error: {err}")))?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("Relationships")))
            .map_err(|err| XlsByeError::Xml(format!("rels write error: {err}")))?;

        Ok(writer.into_inner())
    }

    pub fn rewrite_targets(relationships: &[Relationship]) -> Vec<Relationship> {
        relationships
            .iter()
            .map(|rel| Relationship {
                id: rel.id.clone(),
                rel_type: rel.rel_type.clone(),
                target: rewrite_relationship_target(&rel.target, rel.target_mode),
                target_mode: rel.target_mode,
            })
            .collect()
    }

    pub fn rewrite_relationships_part_name(path: &str) -> String {
        rewrite_relationships_part_name(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_internal_and_external_relationships() {
        let xml = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.bin"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com" TargetMode="External"/>
</Relationships>"#;

        let rels = RelationshipsParser::from_xml(xml).expect("rels should parse");
        assert_eq!(rels.len(), 2);
        assert_eq!(rels[0].target_mode, TargetMode::Internal);
        assert_eq!(rels[1].target_mode, TargetMode::External);
    }

    #[test]
    fn writes_rewritten_internal_targets() {
        let rels = vec![
            Relationship {
                id: "rId1".to_string(),
                rel_type: "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet".to_string(),
                target: "worksheets/sheet1.bin".to_string(),
                target_mode: TargetMode::Internal,
            },
            Relationship {
                id: "rId2".to_string(),
                rel_type: "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink".to_string(),
                target: "https://example.com/sheet1.bin".to_string(),
                target_mode: TargetMode::External,
            },
        ];

        let xml = String::from_utf8(RelationshipsParser::to_xml(&rels).expect("rels should write"))
            .expect("xml should be utf-8");
        assert!(xml.contains("Target=\"worksheets/sheet1.xml\""));
        assert!(xml.contains("TargetMode=\"External\""));
        assert!(xml.contains("Target=\"https://example.com/sheet1.bin\""));
    }

    #[test]
    fn rewrites_rels_file_name() {
        assert_eq!(
            RelationshipsParser::rewrite_relationships_part_name("xl/_rels/workbook.bin.rels"),
            "xl/_rels/workbook.xml.rels"
        );
    }
}
