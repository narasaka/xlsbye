use std::collections::BTreeMap;

use xlsbye_core::content_types::{REL_VBA_PROJECT, VBA_PROJECT_CT, XLSM_WORKBOOK, XLSX_WORKBOOK};
use xlsbye_core::error::Result;
use xlsbye_core::rels::Relationship;
use xlsbye_core::types::OutputFormat;
use xlsbye_opc::manifest::{rewrite_content_type, Manifest};
use xlsbye_opc::normalize::{rewrite_part_name, rewrite_relationship_target, rewrite_relationships_part_name};
use xlsbye_opc::package_reader::PackageReader;
use xlsbye_opc::relationships::RelationshipsParser;

#[derive(Debug, Clone, PartialEq)]
pub struct RewrittenRelationshipsPart {
    pub output_part_name: String,
    pub relationships: Vec<Relationship>,
}

pub struct PackageRewriter;

const REL_XL_BINARY_INDEX: &str = "http://schemas.microsoft.com/office/2006/relationships/xlBinaryIndex";

impl PackageRewriter {
    pub fn rewrite_manifest_xml(manifest: &Manifest, output_format: OutputFormat) -> Result<Vec<u8>> {
        let mut defaults = BTreeMap::new();
        for (extension, content_type) in manifest.defaults() {
            if matches!(output_format, OutputFormat::Xlsx) && content_type == VBA_PROJECT_CT {
                continue;
            }
            defaults.insert(extension.clone(), rewrite_content_type(content_type).to_string());
        }

        let mut overrides = BTreeMap::new();
        for (part_name, content_type) in manifest.overrides() {
            if matches!(output_format, OutputFormat::Xlsx) && content_type == VBA_PROJECT_CT {
                continue;
            }
            let rewritten_part_name = format!("/{}", rewrite_part_name(part_name));
            overrides.insert(
                rewritten_part_name,
                rewrite_content_type(content_type).to_string(),
            );
        }

        let workbook_content_type = match output_format {
            OutputFormat::Xlsx => XLSX_WORKBOOK,
            OutputFormat::Xlsm => XLSM_WORKBOOK,
        };
        overrides.insert("/xl/workbook.xml".to_string(), workbook_content_type.to_string());

        let defaults_vec = defaults.into_iter().collect::<Vec<_>>();
        let overrides_vec = overrides.into_iter().collect::<Vec<_>>();

        let mut out = Vec::new();
        xlsbye_xml::content_types::write_content_types(&mut out, &defaults_vec, &overrides_vec)?;
        Ok(out)
    }

    pub fn rewrite_relationships(
        reader: &PackageReader,
        output_format: OutputFormat,
    ) -> Result<Vec<RewrittenRelationshipsPart>> {
        let mut parts = Vec::new();

        for part_name in reader.part_names()? {
            if !part_name.ends_with(".rels") {
                continue;
            }

            let xml = reader.read_part(&part_name)?;
            let rels = RelationshipsParser::from_xml(&xml)?;
            let rewritten_rels: Vec<Relationship> = rels
                .into_iter()
                .filter(|rel| {
                    !(matches!(output_format, OutputFormat::Xlsx)
                        && rel.rel_type == REL_VBA_PROJECT)
                        && rel.rel_type != REL_XL_BINARY_INDEX
                })
                .map(|rel| Relationship {
                    id: rel.id,
                    rel_type: rel.rel_type,
                    target: rewrite_relationship_target(&rel.target, rel.target_mode),
                    target_mode: rel.target_mode,
                })
                .collect();

            if !rewritten_rels.is_empty() {
                parts.push(RewrittenRelationshipsPart {
                    output_part_name: rewrite_relationships_part_name(&part_name),
                    relationships: rewritten_rels,
                });
            }
        }

        Ok(parts)
    }
}
