use std::fs::File;
use std::path::{Path, PathBuf};

use tracing::debug;
use xlsbye_core::error::Result;
use xlsbye_core::types::OutputFormat;
use xlsbye_opc::package_reader::PackageReader;
use xlsbye_opc::package_writer::PackageWriter;

use crate::chartsheet::transcode_chartsheet;
use crate::external_links::transcode_external_link;
use crate::package_rewrite::PackageRewriter;
use crate::pass_through::PassThrough;
use crate::plan::ConversionPlan;
use crate::shared_strings::transcode_shared_strings;
use crate::styles::transcode_styles;
use crate::workbook::transcode_workbook;
use crate::worksheet::transcode_worksheet;

pub fn convert(input: &Path, output: &Path) -> Result<()> {
    let reader = PackageReader::from_path(input)?;
    let requested_format = requested_output_format(output);
    let plan = ConversionPlan::build(&reader, requested_format)?;

    let actual_output = resolve_output_path(output, plan.output_format)?;
    debug!(
        input = %input.display(),
        output = %actual_output.display(),
        format = ?plan.output_format,
        "starting XLSB conversion"
    );

    let out_file = File::create(&actual_output)?;
    let mut writer = PackageWriter::new(out_file);

    let workbook_bin = reader.read_part(&plan.workbook_bin_part)?;
    let mut workbook_xml = Vec::new();
    let workbook_meta = transcode_workbook(
        &workbook_bin,
        &mut workbook_xml,
        matches!(plan.output_format, OutputFormat::Xlsm),
    )?;
    writer.write_part(&plan.workbook_xml_part, &workbook_xml)?;

    if let (Some(styles_bin_part), Some(styles_xml_part)) =
        (&plan.styles_bin_part, &plan.styles_xml_part)
    {
        let styles_bin = reader.read_part(styles_bin_part)?;
        let mut styles_xml = Vec::new();
        let _ = transcode_styles(&styles_bin, &mut styles_xml)?;
        writer.write_part(styles_xml_part, &styles_xml)?;
    }

    if let (Some(shared_bin_part), Some(shared_xml_part)) = (
        &plan.shared_strings_bin_part,
        &plan.shared_strings_xml_part,
    ) {
        let sst_bin = reader.read_part(shared_bin_part)?;
        let mut sst_xml = Vec::new();
        transcode_shared_strings(&sst_bin, &mut sst_xml)?;
        writer.write_part(shared_xml_part, &sst_xml)?;
    }

    let sheet_names = workbook_meta.formula_sheet_names.clone();
    let defined_names: Vec<(String, String)> = workbook_meta
        .defined_names
        .iter()
        .map(|name| (name.name.clone(), name.formula.clone()))
        .collect();

    for sheet in &plan.sheet_conversions {
        let sheet_bin = reader.read_part(&sheet.input_bin_part)?;
        let mut sheet_xml = Vec::new();
        transcode_worksheet(&sheet_bin, &mut sheet_xml, &sheet_names, &defined_names)?;
        writer.write_part(&sheet.output_xml_part, &sheet_xml)?;
    }

    for link in &plan.external_link_conversions {
        let link_bin = reader.read_part(&link.input_bin_part)?;
        let mut link_xml = Vec::new();
        let _ = transcode_external_link(&link_bin, &mut link_xml)?;
        writer.write_part(&link.output_xml_part, &link_xml)?;
    }

    for chartsheet in &plan.chartsheet_conversions {
        let chartsheet_bin = reader.read_part(&chartsheet.input_bin_part)?;
        let mut chartsheet_xml = Vec::new();
        let _ = transcode_chartsheet(&chartsheet_bin, &mut chartsheet_xml)?;
        writer.write_part(&chartsheet.output_xml_part, &chartsheet_xml)?;
    }

    for comment in &plan.comment_conversions {
        let comment_bin = reader.read_part(&comment.input_bin_part)?;
        let mut comment_xml = Vec::new();
        match crate::comments::transcode_comments(&comment_bin, &mut comment_xml) {
            Ok(_) => {
                writer.write_part(&comment.output_xml_part, &comment_xml)?;
            }
            Err(e) => {
                debug!(part = %comment.input_bin_part, error = %e, "skipping comment part (parse error)");
                let mut empty_comment_xml = Vec::new();
                xlsbye_xml::comments::write_comments(
                    &mut empty_comment_xml,
                    &xlsbye_core::types::ParsedComments {
                        authors: Vec::new(),
                        comments: Vec::new(),
                    },
                )?;
                writer.write_part(&comment.output_xml_part, &empty_comment_xml)?;
            }
        }
    }

    PassThrough::copy_parts(&reader, &mut writer, &plan.pass_through_parts)?;

    let input_manifest = reader.read_manifest()?;
    let rewritten_content_types =
        PackageRewriter::rewrite_manifest_xml(&input_manifest, plan.output_format)?;
    writer.write_part("[Content_Types].xml", &rewritten_content_types)?;

    let rewritten_relationships = PackageRewriter::rewrite_relationships(&reader, plan.output_format)?;
    for part in &rewritten_relationships {
        let mut rels_xml = Vec::new();
        xlsbye_xml::rels::write_relationships(&mut rels_xml, &part.relationships)?;
        writer.write_part(&part.output_part_name, &rels_xml)?;
    }

    let _ = writer.finish()?;
    Ok(())
}

fn resolve_output_path(requested_output: &Path, output_format: OutputFormat) -> Result<PathBuf> {
    let expected_ext = match output_format {
        OutputFormat::Xlsx => "xlsx",
        OutputFormat::Xlsm => "xlsm",
    };

    match requested_output.extension().and_then(|ext| ext.to_str()) {
        Some(ext)
            if ext.eq_ignore_ascii_case("xlsx") || ext.eq_ignore_ascii_case("xlsm") =>
        {
            Ok(requested_output.to_path_buf())
        }
        _ => Ok(requested_output.with_extension(expected_ext)),
    }
}

fn requested_output_format(path: &Path) -> Option<OutputFormat> {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("xlsx") => Some(OutputFormat::Xlsx),
        Some(ext) if ext.eq_ignore_ascii_case("xlsm") => Some(OutputFormat::Xlsm),
        _ => None,
    }
}
