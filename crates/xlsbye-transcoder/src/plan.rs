use std::collections::{HashMap, HashSet};

use xlsbye_biff12::record::workbook::parse_workbook;
use xlsbye_core::content_types::{
    XLSB_CHARTSHEET_CT, XLSB_COMMENTS_CT, XLSB_EXTERNAL_LINK_CT, XLSB_SHARED_STRINGS,
    XLSB_STYLES, XLSB_WORKSHEET,
};
use xlsbye_core::error::{Result, XlsByeError};
use xlsbye_core::path::{bin_to_xml_path, normalize_opc_path};
use xlsbye_core::types::OutputFormat;
use xlsbye_opc::manifest::Manifest;
use xlsbye_opc::package_reader::PackageReader;
use xlsbye_opc::relationships::RelationshipsParser;

use crate::detect::detect_output_format;

const WORKBOOK_PART: &str = "xl/workbook.bin";

#[derive(Debug, Clone, PartialEq)]
pub struct SheetConversion {
    pub rel_id: String,
    pub input_bin_part: String,
    pub output_xml_part: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryPartConversion {
    pub input_bin_part: String,
    pub output_xml_part: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConversionPlan {
    pub output_format: OutputFormat,
    pub workbook_bin_part: String,
    pub workbook_xml_part: String,
    pub styles_bin_part: Option<String>,
    pub styles_xml_part: Option<String>,
    pub shared_strings_bin_part: Option<String>,
    pub shared_strings_xml_part: Option<String>,
    pub workbook_rels_part: String,
    pub sheet_conversions: Vec<SheetConversion>,
    pub external_link_conversions: Vec<BinaryPartConversion>,
    pub chartsheet_conversions: Vec<BinaryPartConversion>,
    pub comment_conversions: Vec<BinaryPartConversion>,
    pub pass_through_parts: Vec<String>,
}

impl ConversionPlan {
    pub fn build(reader: &PackageReader, requested_format: Option<OutputFormat>) -> Result<Self> {
        let output_format = requested_format.unwrap_or(detect_output_format(reader)?);
        let manifest = reader.read_manifest()?;
        let part_names = reader.part_names()?;
        let part_set: HashSet<String> = part_names.iter().cloned().collect();

        if !part_set.contains(WORKBOOK_PART) {
            return Err(XlsByeError::InvalidXlsb(
                "missing required workbook part: xl/workbook.bin".to_string(),
            ));
        }

        let workbook_bin = reader.read_part(WORKBOOK_PART)?;
        let workbook_meta = parse_workbook(&workbook_bin)?;

        let workbook_rels_part = workbook_rels_part_name(WORKBOOK_PART);
        if !part_set.contains(&workbook_rels_part) {
            return Err(XlsByeError::InvalidXlsb(format!(
                "missing required workbook relationships part: {workbook_rels_part}"
            )));
        }

        let workbook_rels_xml = reader.read_part(&workbook_rels_part)?;
        let workbook_rels = RelationshipsParser::from_xml(&workbook_rels_xml)?;
        let rel_map: HashMap<&str, &str> = workbook_rels
            .iter()
            .map(|rel| (rel.id.as_str(), rel.target.as_str()))
            .collect();

        let mut sheet_conversions = Vec::with_capacity(workbook_meta.sheets.len());
        for sheet in &workbook_meta.sheets {
            let target = rel_map.get(sheet.rel_id.as_str()).ok_or_else(|| {
                XlsByeError::InvalidXlsb(format!(
                    "workbook relationship '{}' for sheet '{}' is missing",
                    sheet.rel_id, sheet.name
                ))
            })?;

            let input_bin_part = resolve_target_part(WORKBOOK_PART, target);
            if !input_bin_part.ends_with(".bin") {
                return Err(XlsByeError::InvalidXlsb(format!(
                    "worksheet relationship '{}' for sheet '{}' does not target a .bin part: {}",
                    sheet.rel_id, sheet.name, input_bin_part
                )));
            }
            if !part_set.contains(&input_bin_part) {
                return Err(XlsByeError::InvalidXlsb(format!(
                    "worksheet part '{}' for sheet '{}' is missing",
                    input_bin_part, sheet.name
                )));
            }

            let content_type = manifest.content_type_for_part(&input_bin_part);
            if content_type.is_some_and(|ct| ct == XLSB_WORKSHEET) {
                sheet_conversions.push(SheetConversion {
                    rel_id: sheet.rel_id.clone(),
                    output_xml_part: bin_to_xml_path(&input_bin_part),
                    input_bin_part,
                });
            }
        }

        let styles_bin_part = find_part_by_content_type(&part_set, &manifest, XLSB_STYLES)
            .or_else(|| part_set.contains("xl/styles.bin").then(|| "xl/styles.bin".to_string()));
        let styles_xml_part = styles_bin_part.as_ref().map(|part| bin_to_xml_path(part));

        let shared_strings_bin_part = find_part_by_content_type(&part_set, &manifest, XLSB_SHARED_STRINGS)
            .or_else(|| {
                part_set
                    .contains("xl/sharedStrings.bin")
                    .then(|| "xl/sharedStrings.bin".to_string())
            });
        let shared_strings_xml_part = shared_strings_bin_part
            .as_ref()
            .map(|part| bin_to_xml_path(part));

        let external_link_conversions = find_parts_by_content_type(&part_set, &manifest, XLSB_EXTERNAL_LINK_CT)
            .into_iter()
            .map(|input_bin_part| BinaryPartConversion {
                output_xml_part: bin_to_xml_path(&input_bin_part),
                input_bin_part,
            })
            .collect::<Vec<_>>();

        let chartsheet_conversions = find_parts_by_content_type(&part_set, &manifest, XLSB_CHARTSHEET_CT)
            .into_iter()
            .map(|input_bin_part| BinaryPartConversion {
                output_xml_part: bin_to_xml_path(&input_bin_part),
                input_bin_part,
            })
            .collect::<Vec<_>>();

        let comment_conversions = find_parts_by_content_type(&part_set, &manifest, XLSB_COMMENTS_CT)
            .into_iter()
            .map(|input_bin_part| BinaryPartConversion {
                output_xml_part: bin_to_xml_path(&input_bin_part),
                input_bin_part,
            })
            .collect::<Vec<_>>();

        let mut converted_parts = HashSet::new();
        converted_parts.insert(WORKBOOK_PART.to_string());
        if let Some(part) = &styles_bin_part {
            converted_parts.insert(part.clone());
        }
        if let Some(part) = &shared_strings_bin_part {
            converted_parts.insert(part.clone());
        }
        for sheet in &sheet_conversions {
            converted_parts.insert(sheet.input_bin_part.clone());
        }
        for link in &external_link_conversions {
            converted_parts.insert(link.input_bin_part.clone());
        }
        for chartsheet in &chartsheet_conversions {
            converted_parts.insert(chartsheet.input_bin_part.clone());
        }
        for comment in &comment_conversions {
            converted_parts.insert(comment.input_bin_part.clone());
        }

        let pass_through_parts = part_names
            .into_iter()
            .filter(|name| name != "[Content_Types].xml")
            .filter(|name| !name.ends_with(".rels"))
            .filter(|name| !converted_parts.contains(name))
            .filter(|name| !should_drop_part(name, output_format, &manifest))
            .collect();

        Ok(Self {
            output_format,
            workbook_bin_part: WORKBOOK_PART.to_string(),
            workbook_xml_part: "xl/workbook.xml".to_string(),
            styles_bin_part,
            styles_xml_part,
            shared_strings_bin_part,
            shared_strings_xml_part,
            workbook_rels_part,
            sheet_conversions,
            external_link_conversions,
            chartsheet_conversions,
            comment_conversions,
            pass_through_parts,
        })
    }
}

fn find_parts_by_content_type(
    part_set: &HashSet<String>,
    manifest: &Manifest,
    content_type: &str,
) -> Vec<String> {
    let mut parts = part_set
        .iter()
        .filter(|part| manifest.content_type_for_part(part).is_some_and(|ct| ct == content_type))
        .cloned()
        .collect::<Vec<_>>();
    parts.sort();
    parts
}

fn find_part_by_content_type(
    part_set: &HashSet<String>,
    manifest: &Manifest,
    content_type: &str,
) -> Option<String> {
    part_set
        .iter()
        .find(|part| manifest.content_type_for_part(part).is_some_and(|ct| ct == content_type))
        .cloned()
}

fn workbook_rels_part_name(workbook_part: &str) -> String {
    let normalized = normalize_opc_path(workbook_part);
    let (dir, file) = normalized
        .rsplit_once('/')
        .map_or(("", normalized.as_str()), |(dir, file)| (dir, file));
    if dir.is_empty() {
        format!("_rels/{file}.rels")
    } else {
        format!("{dir}/_rels/{file}.rels")
    }
}

fn resolve_target_part(base_part: &str, target: &str) -> String {
    let normalized_target = target.replace('\\', "/");
    let joined = if normalized_target.starts_with('/') {
        normalized_target
    } else {
        let normalized_base = normalize_opc_path(base_part);
        let base_dir = normalized_base
            .rsplit_once('/')
            .map_or("", |(dir, _)| dir);
        if base_dir.is_empty() {
            normalized_target
        } else {
            format!("{base_dir}/{normalized_target}")
        }
    };

    collapse_relative_segments(&joined)
}

fn collapse_relative_segments(path: &str) -> String {
    let mut out = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            _ => out.push(segment),
        }
    }
    out.join("/")
}

fn should_drop_part(name: &str, output_format: OutputFormat, manifest: &Manifest) -> bool {
    let lower = name.to_lowercase();
    lower.contains("binaryindex")
        || lower == "xl/calcchain.bin"
        || lower == "xl/connections.bin"
        || (matches!(output_format, OutputFormat::Xlsx)
            && manifest
                .content_type_for_part(name)
                .is_some_and(|content_type| content_type == xlsbye_core::content_types::VBA_PROJECT_CT))
}
