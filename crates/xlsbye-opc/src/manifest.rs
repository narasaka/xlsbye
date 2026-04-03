use indexmap::IndexMap;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};
use quick_xml::{Reader, Writer};
use xlsbye_core::content_types::{
    XLSB_CALC_CHAIN, XLSB_CHARTSHEET_CT, XLSB_COMMENTS_CT, XLSB_EXTERNAL_LINK_CT,
    XLSB_PIVOT_CACHE_DEF_CT, XLSB_PIVOT_CACHE_REC_CT, XLSB_PIVOT_TABLE_CT,
    XLSB_SHARED_STRINGS, XLSB_STYLES, XLSB_TABLE, XLSB_WORKBOOK, XLSB_WORKSHEET,
    XLSX_CALC_CHAIN, XLSX_SHARED_STRINGS, XLSX_STYLES, XLSX_TABLE, XLSX_WORKBOOK,
    XLSX_WORKSHEET, CHARTSHEET_CT, COMMENTS_CT, EXTERNAL_LINK_CT, PIVOT_CACHE_DEF_CT,
    PIVOT_CACHE_REC_CT, PIVOT_TABLE_CT,
};
use xlsbye_core::error::{Result, XlsByeError};
use xlsbye_core::path::{bin_to_xml_path, normalize_opc_path};
use xlsbye_core::xml_names::CONTENT_TYPES_NS;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Manifest {
    defaults: IndexMap<String, String>,
    overrides: IndexMap<String, String>,
}

impl Manifest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_xml(xml: &[u8]) -> Result<Self> {
        let mut reader = Reader::from_reader(xml);
        reader.config_mut().trim_text(true);

        let mut buf = Vec::new();
        let mut manifest = Self::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(e)) | Ok(Event::Start(e)) => match e.name().as_ref() {
                    b"Default" => {
                        let mut extension = None;
                        let mut content_type = None;
                        for attr in e.attributes() {
                            let attr = attr.map_err(|err| {
                                XlsByeError::Xml(format!("invalid Default attribute: {err}"))
                            })?;
                            match attr.key.as_ref() {
                                b"Extension" => {
                                    extension = Some(
                                        attr.decode_and_unescape_value(reader.decoder())
                                            .map_err(|err| {
                                                XlsByeError::Xml(format!(
                                                    "invalid Default Extension: {err}"
                                                ))
                                            })?
                                            .to_string(),
                                    )
                                }
                                b"ContentType" => {
                                    content_type = Some(
                                        attr.decode_and_unescape_value(reader.decoder())
                                            .map_err(|err| {
                                                XlsByeError::Xml(format!(
                                                    "invalid Default ContentType: {err}"
                                                ))
                                            })?
                                            .to_string(),
                                    )
                                }
                                _ => {}
                            }
                        }

                        let extension = extension.ok_or_else(|| {
                            XlsByeError::Xml("Default missing Extension".to_string())
                        })?;
                        let content_type = content_type.ok_or_else(|| {
                            XlsByeError::Xml("Default missing ContentType".to_string())
                        })?;
                        manifest.defaults.insert(extension, content_type);
                    }
                    b"Override" => {
                        let mut part_name = None;
                        let mut content_type = None;
                        for attr in e.attributes() {
                            let attr = attr.map_err(|err| {
                                XlsByeError::Xml(format!("invalid Override attribute: {err}"))
                            })?;
                            match attr.key.as_ref() {
                                b"PartName" => {
                                    part_name = Some(
                                        attr.decode_and_unescape_value(reader.decoder())
                                            .map_err(|err| {
                                                XlsByeError::Xml(format!(
                                                    "invalid Override PartName: {err}"
                                                ))
                                            })?
                                            .to_string(),
                                    )
                                }
                                b"ContentType" => {
                                    content_type = Some(
                                        attr.decode_and_unescape_value(reader.decoder())
                                            .map_err(|err| {
                                                XlsByeError::Xml(format!(
                                                    "invalid Override ContentType: {err}"
                                                ))
                                            })?
                                            .to_string(),
                                    )
                                }
                                _ => {}
                            }
                        }

                        let part_name = part_name.ok_or_else(|| {
                            XlsByeError::Xml("Override missing PartName".to_string())
                        })?;
                        let content_type = content_type.ok_or_else(|| {
                            XlsByeError::Xml("Override missing ContentType".to_string())
                        })?;
                        manifest
                            .overrides
                            .insert(normalize_override_part_name(&part_name), content_type);
                    }
                    _ => {}
                },
                Ok(Event::Eof) => break,
                Err(err) => return Err(XlsByeError::Xml(format!("manifest parse error: {err}"))),
                _ => {}
            }
            buf.clear();
        }

        Ok(manifest)
    }

    pub fn to_xml(&self) -> Result<Vec<u8>> {
        let rewritten = self.rewritten_for_xlsx();
        let mut writer = Writer::new(Vec::new());

        writer
            .write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), Some("yes"))))
            .map_err(|err| XlsByeError::Xml(format!("manifest write error: {err}")))?;

        let mut root = BytesStart::new("Types");
        root.push_attribute(("xmlns", CONTENT_TYPES_NS));
        writer
            .write_event(Event::Start(root))
            .map_err(|err| XlsByeError::Xml(format!("manifest write error: {err}")))?;

        for (extension, content_type) in &rewritten.defaults {
            let mut elem = BytesStart::new("Default");
            elem.push_attribute(("Extension", extension.as_str()));
            elem.push_attribute(("ContentType", content_type.as_str()));
            writer
                .write_event(Event::Empty(elem))
                .map_err(|err| XlsByeError::Xml(format!("manifest write error: {err}")))?;
        }

        for (part_name, content_type) in &rewritten.overrides {
            let mut elem = BytesStart::new("Override");
            elem.push_attribute(("PartName", part_name.as_str()));
            elem.push_attribute(("ContentType", content_type.as_str()));
            writer
                .write_event(Event::Empty(elem))
                .map_err(|err| XlsByeError::Xml(format!("manifest write error: {err}")))?;
        }

        writer
            .write_event(Event::End(BytesEnd::new("Types")))
            .map_err(|err| XlsByeError::Xml(format!("manifest write error: {err}")))?;

        Ok(writer.into_inner())
    }

    pub fn set_default(&mut self, extension: impl Into<String>, content_type: impl Into<String>) {
        self.defaults.insert(extension.into(), content_type.into());
    }

    pub fn set_override(&mut self, part_name: impl AsRef<str>, content_type: impl Into<String>) {
        self.overrides.insert(
            normalize_override_part_name(part_name.as_ref()),
            content_type.into(),
        );
    }

    pub fn defaults(&self) -> &IndexMap<String, String> {
        &self.defaults
    }

    pub fn overrides(&self) -> &IndexMap<String, String> {
        &self.overrides
    }

    pub fn content_type_for_part(&self, part_name: &str) -> Option<&str> {
        let normalized = normalize_opc_path(part_name);
        let key = format!("/{normalized}");

        if let Some(ct) = self.overrides.get(&key) {
            return Some(ct.as_str());
        }

        let extension = normalized.rsplit('.').next()?;
        self.defaults.get(extension).map(String::as_str)
    }

    pub fn rewritten_for_xlsx(&self) -> Self {
        let mut rewritten = Manifest::new();

        for (extension, content_type) in &self.defaults {
            let mapped = rewrite_content_type(content_type);
            rewritten.defaults.insert(extension.clone(), mapped.to_string());
        }

        for (part_name, content_type) in &self.overrides {
            let normalized = normalize_opc_path(part_name);
            let mapped_part_name = format!("/{}", bin_to_xml_path(&normalized));
            let mapped = rewrite_content_type(content_type);
            rewritten
                .overrides
                .insert(mapped_part_name, mapped.to_string());
        }

        rewritten
    }
}

fn normalize_override_part_name(part_name: &str) -> String {
    let normalized = normalize_opc_path(part_name);
    format!("/{normalized}")
}

pub fn rewrite_content_type(content_type: &str) -> &str {
    match content_type {
        XLSB_WORKBOOK => XLSX_WORKBOOK,
        XLSB_WORKSHEET => XLSX_WORKSHEET,
        XLSB_STYLES => XLSX_STYLES,
        XLSB_SHARED_STRINGS => XLSX_SHARED_STRINGS,
        XLSB_TABLE => XLSX_TABLE,
        XLSB_CALC_CHAIN => XLSX_CALC_CHAIN,
        XLSB_PIVOT_TABLE_CT => PIVOT_TABLE_CT,
        XLSB_PIVOT_CACHE_DEF_CT => PIVOT_CACHE_DEF_CT,
        XLSB_PIVOT_CACHE_REC_CT => PIVOT_CACHE_REC_CT,
        XLSB_COMMENTS_CT => COMMENTS_CT,
        XLSB_EXTERNAL_LINK_CT => EXTERNAL_LINK_CT,
        XLSB_CHARTSHEET_CT => CHARTSHEET_CT,
        _ => content_type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xlsbye_core::content_types::{XLSB_WORKBOOK, XLSB_WORKSHEET, XLSX_WORKBOOK};

    #[test]
    fn parses_defaults_and_overrides() {
        let xml = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/>
  <Override PartName="/xl/workbook.bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/>
  <Override PartName="/xl/worksheets/sheet1.bin" ContentType="application/vnd.ms-excel.worksheet"/>
</Types>"#;

        let manifest = Manifest::from_xml(xml).expect("manifest should parse");
        assert_eq!(manifest.defaults().get("rels").map(String::as_str), Some("application/vnd.openxmlformats-package.relationships+xml"));
        assert_eq!(manifest.content_type_for_part("xl/workbook.bin"), Some(XLSB_WORKBOOK));
        assert_eq!(manifest.content_type_for_part("/xl/worksheets/sheet1.bin"), Some(XLSB_WORKSHEET));
    }

    #[test]
    fn writes_rewritten_content_types_and_part_names() {
        let mut manifest = Manifest::new();
        manifest.set_default("rels", "application/vnd.openxmlformats-package.relationships+xml");
        manifest.set_override("/xl/workbook.bin", XLSB_WORKBOOK);
        manifest.set_override("/xl/worksheets/sheet1.bin", XLSB_WORKSHEET);

        let xml = String::from_utf8(manifest.to_xml().expect("manifest should serialize"))
            .expect("xml should be utf-8");

        assert!(xml.contains("PartName=\"/xl/workbook.xml\""));
        assert!(xml.contains("PartName=\"/xl/worksheets/sheet1.xml\""));
        assert!(xml.contains(XLSX_WORKBOOK));
        assert!(!xml.contains("worksheet.bin"));
    }

    #[test]
    fn rewrite_content_types_maps_known_binary_types() {
        assert_eq!(rewrite_content_type(XLSB_WORKBOOK), XLSX_WORKBOOK);
        assert_eq!(rewrite_content_type("application/custom"), "application/custom");
    }
}
