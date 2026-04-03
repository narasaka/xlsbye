use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xlsbye_biff12::record::ids::{
    BRT_BEGIN_EXTERN_SHEET, BRT_BEGIN_SST, BRT_BEGIN_SUP_BOOK, BRT_BUNDLE_SH, BRT_CELL_REAL,
    BRT_END_SST, BRT_ROW_HDR, BRT_SST_ITEM, BRT_WB_PROP, BRT_WS_DIM,
};
use xlsbye_core::content_types::{
    DRAWING_CT, THEME_CT, VBA_PROJECT_CT, XLSB_CHARTSHEET_CT, XLSB_EXTERNAL_LINK_CT,
    XLSB_SHARED_STRINGS, XLSB_STYLES, XLSB_WORKBOOK, XLSB_WORKSHEET, XLSM_WORKBOOK,
    XLSX_WORKBOOK,
};
use xlsbye_opc::package_reader::PackageReader;
use xlsbye_opc::package_writer::PackageWriter;
use xlsbye_transcoder::pipeline::convert;

#[test]
fn converts_minimal_xlsb_package_end_to_end() {
    let test_dir = unique_test_dir("pipeline-basic");
    fs::create_dir_all(&test_dir).expect("create test directory");

    let input_path = test_dir.join("input.xlsb");
    write_synthetic_xlsb(&input_path, false);

    let output_path = test_dir.join("out.xlsx");
    convert(&input_path, &output_path).expect("convert xlsb to xlsx");

    let output_pkg = PackageReader::from_path(&output_path).expect("open output package");
    let parts = output_pkg.part_names().expect("enumerate output parts");

    assert!(parts.iter().any(|p| p == "xl/workbook.xml"));
    assert!(parts.iter().any(|p| p == "xl/styles.xml"));
    assert!(parts.iter().any(|p| p == "xl/sharedStrings.xml"));
    assert!(parts.iter().any(|p| p == "xl/worksheets/sheet1.xml"));
    assert!(parts.iter().any(|p| p == "xl/externalLinks/externalLink1.xml"));
    assert!(parts.iter().any(|p| p == "xl/chartsheets/sheet2.xml"));
    assert!(parts.iter().any(|p| p == "xl/_rels/workbook.xml.rels"));
    assert!(parts.iter().any(|p| p == "_rels/.rels"));

    assert!(!parts.iter().any(|p| p == "xl/workbook.bin"));
    assert!(!parts.iter().any(|p| p == "xl/styles.bin"));
    assert!(!parts.iter().any(|p| p == "xl/sharedStrings.bin"));
    assert!(!parts.iter().any(|p| p == "xl/worksheets/sheet1.bin"));
    assert!(!parts.iter().any(|p| p == "xl/externalLinks/externalLink1.bin"));
    assert!(!parts.iter().any(|p| p == "xl/chartsheets/sheet2.bin"));

    let content_types = String::from_utf8(
        output_pkg
            .read_part("[Content_Types].xml")
            .expect("read content types"),
    )
    .expect("utf-8 content types");
    assert!(content_types.contains("/xl/workbook.xml"));
    assert!(content_types.contains(XLSX_WORKBOOK));

    let root_rels = String::from_utf8(output_pkg.read_part("_rels/.rels").expect("read root rels"))
        .expect("utf-8 root rels");
    assert!(root_rels.contains("Target=\"xl/workbook.xml\""));

    let wb_rels = String::from_utf8(
        output_pkg
            .read_part("xl/_rels/workbook.xml.rels")
            .expect("read workbook rels"),
    )
    .expect("utf-8 workbook rels");
    assert!(wb_rels.contains("worksheets/sheet1.xml"));
    assert!(wb_rels.contains("externalLinks/externalLink1.xml"));
    assert!(wb_rels.contains("chartsheets/sheet2.xml"));
    assert!(wb_rels.contains("styles.xml"));
    assert!(wb_rels.contains("sharedStrings.xml"));

    let external_link = String::from_utf8(
        output_pkg
            .read_part("xl/externalLinks/externalLink1.xml")
            .expect("read external link"),
    )
    .expect("utf-8 external link");
    assert!(external_link.contains("<externalLink"));
    assert!(external_link.contains("<sheetName val=\"ExtSheet\"/>"));

    let chartsheet = String::from_utf8(
        output_pkg
            .read_part("xl/chartsheets/sheet2.xml")
            .expect("read chartsheet"),
    )
    .expect("utf-8 chartsheet");
    assert!(chartsheet.contains("<chartsheet"));
    assert!(chartsheet.contains("<drawing r:id=\"rId1\"/>"));

    fs::remove_dir_all(&test_dir).expect("cleanup test directory");
}

#[test]
fn macro_packages_strip_vba_when_xlsx_is_requested() {
    let test_dir = unique_test_dir("pipeline-macro");
    fs::create_dir_all(&test_dir).expect("create test directory");

    let input_path = test_dir.join("input.xlsb");
    write_synthetic_xlsb(&input_path, true);

    let xlsx_output = test_dir.join("out.xlsx");
    convert(&input_path, &xlsx_output).expect("xlsx conversion should strip macros");

    let xlsx_pkg = PackageReader::from_path(&xlsx_output).expect("open xlsx output package");
    let xlsx_content_types = String::from_utf8(
        xlsx_pkg
            .read_part("[Content_Types].xml")
            .expect("read xlsx content types"),
    )
    .expect("utf-8 xlsx content types");
    assert!(xlsx_content_types.contains(XLSX_WORKBOOK));
    assert!(!xlsx_content_types.contains(VBA_PROJECT_CT));

    let xlsx_parts = xlsx_pkg.part_names().expect("list xlsx parts");
    assert!(!xlsx_parts.iter().any(|p| p == "xl/vbaProject.bin"));

    let workbook_rels = String::from_utf8(
        xlsx_pkg
            .read_part("xl/_rels/workbook.xml.rels")
            .expect("read xlsx workbook rels"),
    )
    .expect("utf-8 xlsx workbook rels");
    assert!(!workbook_rels.contains("vbaProject"));

    let output_without_ext = test_dir.join("out");
    convert(&input_path, &output_without_ext).expect("convert xlsb macro package");

    let xlsm_output = output_without_ext.with_extension("xlsm");
    assert!(xlsm_output.exists());

    let output_pkg = PackageReader::from_path(&xlsm_output).expect("open output package");
    let content_types = String::from_utf8(
        output_pkg
            .read_part("[Content_Types].xml")
            .expect("read content types"),
    )
    .expect("utf-8 content types");
    assert!(content_types.contains(XLSM_WORKBOOK));
    assert!(content_types.contains(&format!(
        "PartName=\"/xl/workbook.xml\" ContentType=\"{XLSM_WORKBOOK}\""
    )));

    let parts = output_pkg.part_names().expect("list parts");
    assert!(parts.iter().any(|p| p == "xl/vbaProject.bin"));

    fs::remove_dir_all(&test_dir).expect("cleanup test directory");
}

#[test]
fn returns_error_for_non_zip_input() {
    let test_dir = unique_test_dir("pipeline-invalid");
    fs::create_dir_all(&test_dir).expect("create test directory");

    let input_path = test_dir.join("invalid.xlsb");
    fs::write(&input_path, b"not a zip file").expect("write invalid input");

    let output_path = test_dir.join("out.xlsx");
    let err = convert(&input_path, &output_path).expect_err("invalid input should fail");
    assert!(format!("{err}").contains("ZIP error"));

    fs::remove_dir_all(&test_dir).expect("cleanup test directory");
}

fn write_synthetic_xlsb(path: &Path, include_vba: bool) {
    let mut writer = PackageWriter::new(File::create(path).expect("create package file"));

    writer
        .write_part("[Content_Types].xml", build_content_types_xml(include_vba).as_bytes())
        .expect("write content types");
    writer
        .write_part("_rels/.rels", root_rels_xml().as_bytes())
        .expect("write root rels");
    writer
        .write_part("xl/workbook.bin", &workbook_bin())
        .expect("write workbook.bin");
    writer
        .write_part("xl/_rels/workbook.bin.rels", workbook_rels_xml(include_vba).as_bytes())
        .expect("write workbook rels");
    writer
        .write_part("xl/worksheets/sheet1.bin", &worksheet_bin())
        .expect("write worksheet.bin");
    writer
        .write_part("xl/styles.bin", &[])
        .expect("write styles.bin");
    writer
        .write_part("xl/sharedStrings.bin", &shared_strings_bin())
        .expect("write sharedStrings.bin");
    writer
        .write_part("xl/theme/theme1.xml", b"<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"/>")
        .expect("write theme");
    writer
        .write_part("xl/externalLinks/externalLink1.bin", &external_link_bin())
        .expect("write external link.bin");
    writer
        .write_part(
            "xl/externalLinks/_rels/externalLink1.bin.rels",
            external_link_rels_xml().as_bytes(),
        )
        .expect("write external link rels");
    writer
        .write_part("xl/chartsheets/sheet2.bin", &chartsheet_bin())
        .expect("write chartsheet.bin");
    writer
        .write_part(
            "xl/chartsheets/_rels/sheet2.bin.rels",
            chartsheet_rels_xml().as_bytes(),
        )
        .expect("write chartsheet rels");
    writer
        .write_part(
            "xl/drawings/drawing1.xml",
            b"<xdr:wsDr xmlns:xdr=\"http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing\"/>",
        )
        .expect("write drawing");
    writer
        .write_part("docProps/core.xml", b"<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\"/>")
        .expect("write core props");
    writer
        .write_part("docProps/app.xml", b"<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"/>")
        .expect("write app props");

    if include_vba {
        writer
            .write_part("xl/vbaProject.bin", b"vba-project")
            .expect("write vba project");
    }

    let _ = writer.finish().expect("finish package");
}

fn build_content_types_xml(include_vba: bool) -> String {
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/>
  <Override PartName="/xl/workbook.bin" ContentType="{XLSB_WORKBOOK}"/>
  <Override PartName="/xl/worksheets/sheet1.bin" ContentType="{XLSB_WORKSHEET}"/>
  <Override PartName="/xl/styles.bin" ContentType="{XLSB_STYLES}"/>
  <Override PartName="/xl/sharedStrings.bin" ContentType="{XLSB_SHARED_STRINGS}"/>
  <Override PartName="/xl/externalLinks/externalLink1.bin" ContentType="{XLSB_EXTERNAL_LINK_CT}"/>
  <Override PartName="/xl/chartsheets/sheet2.bin" ContentType="{XLSB_CHARTSHEET_CT}"/>
  <Override PartName="/xl/drawings/drawing1.xml" ContentType="{DRAWING_CT}"/>
  <Override PartName="/xl/theme/theme1.xml" ContentType="{THEME_CT}"/>
</Types>"#
    );

    if include_vba {
        xml = xml.replace(
            "</Types>",
            &format!(
                "  <Override PartName=\"/xl/vbaProject.bin\" ContentType=\"{VBA_PROJECT_CT}\"/>\n</Types>"
            ),
        );
    }

    xml
}

fn root_rels_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.bin"/>
</Relationships>"#
}

fn workbook_rels_xml(include_vba: bool) -> String {
    let mut rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.bin"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.bin"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.bin"/>
  <Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink" Target="externalLinks/externalLink1.bin"/>
  <Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet" Target="chartsheets/sheet2.bin"/>
</Relationships>"#,
    );

    if include_vba {
        rels = rels.replace(
            "</Relationships>",
            "  <Relationship Id=\"rId6\" Type=\"http://schemas.microsoft.com/office/2006/relationships/vbaProject\" Target=\"vbaProject.bin\"/>\n</Relationships>",
        );
    }

    rels
}

fn external_link_rels_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLinkPath" Target="https://example.com/book.xlsx" TargetMode="External"/>
</Relationships>"#
}

fn chartsheet_rels_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="../drawings/drawing1.xml"/>
</Relationships>"#
}

fn workbook_bin() -> Vec<u8> {
    let wb_prop = encode_record(BRT_WB_PROP.as_u16(), &0u32.to_le_bytes());

    let mut bundle_sheet = Vec::new();
    bundle_sheet.extend_from_slice(&0u32.to_le_bytes());
    bundle_sheet.extend_from_slice(&1u32.to_le_bytes());
    push_wide_string(&mut bundle_sheet, "rId1");
    push_wide_string(&mut bundle_sheet, "Sheet1");
    let sheet_record = encode_record(BRT_BUNDLE_SH.as_u16(), &bundle_sheet);

    let mut chart_sheet = Vec::new();
    chart_sheet.extend_from_slice(&0u32.to_le_bytes());
    chart_sheet.extend_from_slice(&2u32.to_le_bytes());
    push_wide_string(&mut chart_sheet, "rId5");
    push_wide_string(&mut chart_sheet, "Chart1");
    let chart_sheet_record = encode_record(BRT_BUNDLE_SH.as_u16(), &chart_sheet);

    let mut out = Vec::new();
    out.extend_from_slice(&wb_prop);
    out.extend_from_slice(&sheet_record);
    out.extend_from_slice(&chart_sheet_record);
    out
}

fn external_link_bin() -> Vec<u8> {
    let mut sup_book = vec![0u8, 0u8];
    push_wide_string(&mut sup_book, "rId1");

    let mut extern_sheet = vec![0u8, 0u8, 0u8, 0u8];
    push_wide_string(&mut extern_sheet, "ExtSheet");

    let mut out = Vec::new();
    out.extend_from_slice(&encode_record(BRT_BEGIN_SUP_BOOK.as_u16(), &sup_book));
    out.extend_from_slice(&encode_record(
        BRT_BEGIN_EXTERN_SHEET.as_u16(),
        &extern_sheet,
    ));
    out
}

fn chartsheet_bin() -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&0u32.to_le_bytes());
    push_wide_string(&mut payload, "rId1");
    encode_record(0x2000, &payload)
}

fn worksheet_bin() -> Vec<u8> {
    let mut out = Vec::new();

    let mut dim = Vec::new();
    dim.extend_from_slice(&0u32.to_le_bytes());
    dim.extend_from_slice(&0u32.to_le_bytes());
    dim.extend_from_slice(&0u32.to_le_bytes());
    dim.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_WS_DIM.as_u16(), &dim));

    let mut row = Vec::new();
    row.extend_from_slice(&0u32.to_le_bytes());
    row.extend_from_slice(&0u32.to_le_bytes());
    row.extend_from_slice(&300u16.to_le_bytes());
    row.extend_from_slice(&0x2000u16.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_ROW_HDR.as_u16(), &row));

    let mut number_cell = Vec::new();
    number_cell.extend_from_slice(&0u32.to_le_bytes());
    number_cell.extend_from_slice(&0u32.to_le_bytes());
    number_cell.extend_from_slice(&123.0f64.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_CELL_REAL.as_u16(), &number_cell));

    out
}

fn shared_strings_bin() -> Vec<u8> {
    let mut begin = Vec::new();
    begin.extend_from_slice(&1u32.to_le_bytes());
    begin.extend_from_slice(&1u32.to_le_bytes());

    let mut item = vec![0u8];
    push_wide_string(&mut item, "hello");

    let mut out = Vec::new();
    out.extend_from_slice(&encode_record(BRT_BEGIN_SST.as_u16(), &begin));
    out.extend_from_slice(&encode_record(BRT_SST_ITEM.as_u16(), &item));
    out.extend_from_slice(&encode_record(BRT_END_SST.as_u16(), &[]));
    out
}

fn encode_record(record_type: u16, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&encode_varint(u32::from(record_type)));
    out.extend_from_slice(&encode_varint(payload.len() as u32));
    out.extend_from_slice(payload);
    out
}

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

fn push_wide_string(buf: &mut Vec<u8>, value: &str) {
    let chars = value.encode_utf16().collect::<Vec<_>>();
    buf.extend_from_slice(&(chars.len() as u32).to_le_bytes());
    for ch in chars {
        buf.extend_from_slice(&ch.to_le_bytes());
    }
}

fn unique_test_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("xlsbye-{name}-{nanos}"))
}
