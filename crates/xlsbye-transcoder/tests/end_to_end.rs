use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use xlsbye_biff12::record::ids::{
    BRT_BEGIN_BOOK, BRT_BEGIN_BORDERS, BRT_BEGIN_CELL_STYLE_XFS, BRT_BEGIN_CELL_XFS,
    BRT_BEGIN_FILLS, BRT_BEGIN_FMTS, BRT_BEGIN_FONTS, BRT_BEGIN_SST, BRT_BEGIN_STYLE_SHEET,
    BRT_BORDER, BRT_BUNDLE_SH, BRT_CELL_BOOL, BRT_CELL_ERROR, BRT_CELL_ISST, BRT_CELL_REAL,
    BRT_CELL_ST, BRT_COL_INFO, BRT_DEFINED_NAME, BRT_END_BOOK, BRT_END_BORDERS,
    BRT_END_CELL_STYLE_XFS, BRT_END_CELL_XFS, BRT_END_FILLS, BRT_END_FMTS, BRT_END_FONTS,
    BRT_END_SST, BRT_END_STYLE_SHEET, BRT_FILL, BRT_FMLA_NUM, BRT_FMT, BRT_FONT,
    BRT_MERGE_CELL, BRT_ROW_HDR, BRT_SST_ITEM, BRT_WB_PROP, BRT_WS_DIM, BRT_XF,
};
use xlsbye_core::content_types::{
    XLSB_SHARED_STRINGS, XLSB_STYLES, XLSB_WORKBOOK, XLSB_WORKSHEET, XLSX_SHARED_STRINGS,
    XLSX_STYLES, XLSX_WORKBOOK, XLSX_WORKSHEET,
};
use xlsbye_opc::package_reader::PackageReader;
use xlsbye_opc::package_writer::PackageWriter;
use xlsbye_transcoder::pipeline::convert;

#[test]
fn converts_synthetic_xlsb_with_all_features() {
    let xlsb_bytes = build_test_xlsb();
    let test_dir = unique_test_dir("end-to-end");
    fs::create_dir_all(&test_dir).expect("create test directory");

    let input_path = test_dir.join("input.xlsb");
    let output_path = test_dir.join("output.xlsx");
    fs::write(&input_path, &xlsb_bytes).expect("write synthetic xlsb");

    convert(&input_path, &output_path).expect("convert xlsb to xlsx");

    let output_pkg = PackageReader::from_path(&output_path).expect("open output xlsx");
    let parts = output_pkg.part_names().expect("list output parts");

    assert!(parts.iter().any(|p| p == "[Content_Types].xml"));
    assert!(parts.iter().any(|p| p == "_rels/.rels"));
    assert!(parts.iter().any(|p| p == "xl/workbook.xml"));
    assert!(parts.iter().any(|p| p == "xl/_rels/workbook.xml.rels"));
    assert!(parts.iter().any(|p| p == "xl/styles.xml"));
    assert!(parts.iter().any(|p| p == "xl/sharedStrings.xml"));
    assert!(parts.iter().any(|p| p == "xl/worksheets/sheet1.xml"));
    assert!(parts.iter().any(|p| p == "xl/worksheets/sheet2.xml"));
    assert!(!parts.iter().any(|p| p.ends_with(".bin")));

    let content_types = read_part_utf8(&output_pkg, "[Content_Types].xml");
    assert!(content_types.contains(XLSX_WORKBOOK));
    assert!(content_types.contains(XLSX_WORKSHEET));
    assert!(content_types.contains(XLSX_STYLES));
    assert!(content_types.contains(XLSX_SHARED_STRINGS));
    assert!(!content_types.contains(XLSB_WORKBOOK));
    assert!(!content_types.contains(XLSB_WORKSHEET));
    assert!(!content_types.contains(XLSB_STYLES));
    assert!(!content_types.contains(XLSB_SHARED_STRINGS));
    assert!(!content_types.contains("workbook.bin"));
    assert!(!content_types.contains("sheet1.bin"));

    let workbook_xml = read_part_utf8(&output_pkg, "xl/workbook.xml");
    assert!(workbook_xml.contains("<sheet name=\"Sheet1\""));
    assert!(workbook_xml.contains("<sheet name=\"Hidden\""));
    assert!(workbook_xml.contains("name=\"Hidden\" sheetId=\"2\" r:id=\"rId2\" state=\"hidden\""));
    assert!(workbook_xml.contains("<definedName name=\"GlobalRange\""));

    let styles_xml = read_part_utf8(&output_pkg, "xl/styles.xml");
    assert!(styles_xml.contains("<font>"));
    assert!(styles_xml.contains("<fills count=\"2\""));
    assert!(styles_xml.contains("<borders count=\"1\""));
    assert!(styles_xml.contains("<numFmt numFmtId=\"164\" formatCode=\"yyyy-mm-dd\""));
    assert!(styles_xml.contains("<cellXfs count=\"2\""));
    assert!(styles_xml.contains("<b/>"));

    let shared_strings_xml = read_part_utf8(&output_pkg, "xl/sharedStrings.xml");
    assert!(shared_strings_xml.contains("<t>Hello</t>"));
    assert!(shared_strings_xml.contains("<t>World</t>"));
    assert!(shared_strings_xml.contains("<t>Test</t>"));

    let sheet1_xml = read_part_utf8(&output_pkg, "xl/worksheets/sheet1.xml");
    assert!(sheet1_xml.contains("<dimension ref=\"A1:E2\"/>"));
    assert!(sheet1_xml.contains("<sheetFormatPr "));
    assert!(sheet1_xml.contains("<col min=\"1\" max=\"3\" width=\"12\" customWidth=\"1\"/>"));
    assert!(sheet1_xml.contains("<col min=\"4\" max=\"5\" width=\"20\" style=\"1\" customWidth=\"1\"/>"));
    assert!(sheet1_xml.contains("<row r=\"1\" spans=\"1:5\" ht=\"15\" customHeight=\"1\" x14ac:dyDescent=\"0.2\">"));
    assert!(sheet1_xml.contains("<row r=\"2\""));
    assert!(sheet1_xml.contains("ht=\"18\" customHeight=\"1\" s=\"1\" customFormat=\"1\""));
    assert!(sheet1_xml.contains("<c r=\"A1\" s=\"0\">"));
    assert!(sheet1_xml.contains("<v>123.25"));
    assert!(sheet1_xml.contains("<c r=\"B1\""));
    assert!(sheet1_xml.contains("t=\"s\""));
    assert!(sheet1_xml.contains("<v>0</v>"));
    assert!(sheet1_xml.contains("<c r=\"C1\""));
    assert!(sheet1_xml.contains("t=\"b\""));
    assert!(sheet1_xml.contains("<v>1</v>"));
    assert!(sheet1_xml.contains("<c r=\"D1\""));
    assert!(sheet1_xml.contains("t=\"e\""));
    assert!(sheet1_xml.contains("#REF!"));
    assert!(sheet1_xml.contains("<c r=\"E1\""));
    assert!(sheet1_xml.contains("t=\"inlineStr\""));
    assert!(sheet1_xml.contains("Inline"));
    assert!(sheet1_xml.contains("<c r=\"A2\" s=\"1\">"));
    assert!(sheet1_xml.contains("<f>1+2</f>"));
    assert!(sheet1_xml.contains("<v>3</v>"));
    assert!(sheet1_xml.contains("<mergeCell ref=\"A1:B1\"/>"));

    let root_rels = read_part_utf8(&output_pkg, "_rels/.rels");
    assert!(root_rels.contains("Target=\"xl/workbook.xml\""));
    assert!(!root_rels.contains(".bin\""));

    let workbook_rels = read_part_utf8(&output_pkg, "xl/_rels/workbook.xml.rels");
    assert!(workbook_rels.contains("worksheets/sheet1.xml"));
    assert!(workbook_rels.contains("worksheets/sheet2.xml"));
    assert!(workbook_rels.contains("styles.xml"));
    assert!(workbook_rels.contains("sharedStrings.xml"));
    assert!(!workbook_rels.contains(".bin\""));

    fs::remove_dir_all(&test_dir).expect("cleanup test directory");
}

fn build_test_xlsb() -> Vec<u8> {
    let mut writer = PackageWriter::new(Cursor::new(Vec::new()));

    writer
        .write_part("[Content_Types].xml", content_types_xml().as_bytes())
        .expect("write content types");
    writer
        .write_part("_rels/.rels", root_rels_xml().as_bytes())
        .expect("write root rels");
    writer
        .write_part("xl/workbook.bin", &build_workbook_bin())
        .expect("write workbook.bin");
    writer
        .write_part("xl/_rels/workbook.bin.rels", workbook_rels_xml().as_bytes())
        .expect("write workbook rels");
    writer
        .write_part("xl/styles.bin", &build_styles_bin())
        .expect("write styles.bin");
    writer
        .write_part("xl/sharedStrings.bin", &build_shared_strings_bin())
        .expect("write sharedStrings.bin");
    writer
        .write_part("xl/worksheets/sheet1.bin", &build_sheet1_bin())
        .expect("write sheet1.bin");
    writer
        .write_part("xl/worksheets/sheet2.bin", &build_sheet2_bin())
        .expect("write sheet2.bin");

    writer
        .finish()
        .expect("finish synthetic xlsb")
        .into_inner()
}

fn content_types_xml() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/>
  <Override PartName="/xl/workbook.bin" ContentType="{XLSB_WORKBOOK}"/>
  <Override PartName="/xl/worksheets/sheet1.bin" ContentType="{XLSB_WORKSHEET}"/>
  <Override PartName="/xl/worksheets/sheet2.bin" ContentType="{XLSB_WORKSHEET}"/>
  <Override PartName="/xl/styles.bin" ContentType="{XLSB_STYLES}"/>
  <Override PartName="/xl/sharedStrings.bin" ContentType="{XLSB_SHARED_STRINGS}"/>
</Types>"#
    )
}

fn root_rels_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.bin"/>
</Relationships>"#
}

fn workbook_rels_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.bin"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.bin"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.bin"/>
  <Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.bin"/>
</Relationships>"#
}

fn build_workbook_bin() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&encode_record(BRT_BEGIN_BOOK.as_u16(), &[]));
    out.extend_from_slice(&encode_record(BRT_WB_PROP.as_u16(), &0u32.to_le_bytes()));

    let mut visible_sheet = Vec::new();
    visible_sheet.extend_from_slice(&0u32.to_le_bytes());
    visible_sheet.extend_from_slice(&1u32.to_le_bytes());
    visible_sheet.extend_from_slice(&encode_wide_string("rId1"));
    visible_sheet.extend_from_slice(&encode_wide_string("Sheet1"));
    out.extend_from_slice(&encode_record(BRT_BUNDLE_SH.as_u16(), &visible_sheet));

    let mut hidden_sheet = Vec::new();
    hidden_sheet.extend_from_slice(&1u32.to_le_bytes());
    hidden_sheet.extend_from_slice(&2u32.to_le_bytes());
    hidden_sheet.extend_from_slice(&encode_wide_string("rId2"));
    hidden_sheet.extend_from_slice(&encode_wide_string("Hidden"));
    out.extend_from_slice(&encode_record(BRT_BUNDLE_SH.as_u16(), &hidden_sheet));

    let mut defined_name = Vec::new();
    defined_name.extend_from_slice(&0u32.to_le_bytes());
    defined_name.push(0);
    defined_name.extend_from_slice(&u32::MAX.to_le_bytes());
    defined_name.extend_from_slice(&encode_wide_string("GlobalRange"));
    let formula = formula_area_a1_b2();
    defined_name.extend_from_slice(&(formula.len() as u32).to_le_bytes());
    defined_name.extend_from_slice(&formula);
    out.extend_from_slice(&encode_record(BRT_DEFINED_NAME.as_u16(), &defined_name));

    out.extend_from_slice(&encode_record(BRT_END_BOOK.as_u16(), &[]));
    out
}

fn build_styles_bin() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&encode_record(BRT_BEGIN_STYLE_SHEET.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_BEGIN_FMTS.as_u16(), &[]));
    let mut fmt = Vec::new();
    fmt.extend_from_slice(&164u16.to_le_bytes());
    fmt.extend_from_slice(&encode_wide_string("yyyy-mm-dd"));
    out.extend_from_slice(&encode_record(BRT_FMT.as_u16(), &fmt));
    out.extend_from_slice(&encode_record(BRT_END_FMTS.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_BEGIN_FONTS.as_u16(), &[]));
    out.extend_from_slice(&encode_record(BRT_FONT.as_u16(), &font_payload(false)));
    out.extend_from_slice(&encode_record(BRT_FONT.as_u16(), &font_payload(true)));
    out.extend_from_slice(&encode_record(BRT_END_FONTS.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_BEGIN_FILLS.as_u16(), &[]));
    out.extend_from_slice(&encode_record(BRT_FILL.as_u16(), &fill_payload(0)));
    out.extend_from_slice(&encode_record(BRT_FILL.as_u16(), &fill_payload(17)));
    out.extend_from_slice(&encode_record(BRT_END_FILLS.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_BEGIN_BORDERS.as_u16(), &[]));
    out.extend_from_slice(&encode_record(BRT_BORDER.as_u16(), &border_payload()));
    out.extend_from_slice(&encode_record(BRT_END_BORDERS.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_BEGIN_CELL_STYLE_XFS.as_u16(), &[]));
    out.extend_from_slice(&encode_record(BRT_XF.as_u16(), &xf_payload(u16::MAX, 0, 0, 0, 0, 0)));
    out.extend_from_slice(&encode_record(BRT_END_CELL_STYLE_XFS.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_BEGIN_CELL_XFS.as_u16(), &[]));
    out.extend_from_slice(&encode_record(BRT_XF.as_u16(), &xf_payload(0, 0, 0, 0, 0, 0)));
    out.extend_from_slice(&encode_record(BRT_XF.as_u16(), &xf_payload(0, 164, 1, 1, 0, 0x07)));
    out.extend_from_slice(&encode_record(BRT_END_CELL_XFS.as_u16(), &[]));

    out.extend_from_slice(&encode_record(BRT_END_STYLE_SHEET.as_u16(), &[]));
    out
}

fn font_payload(bold: bool) -> Vec<u8> {
    let mut font = Vec::new();
    font.extend_from_slice(&220u16.to_le_bytes());
    font.extend_from_slice(&(if bold { 0x0001u16 } else { 0u16 }).to_le_bytes());
    font.extend_from_slice(&(if bold { 700u16 } else { 400u16 }).to_le_bytes());
    font.extend_from_slice(&0u16.to_le_bytes());
    font.push(0);
    font.push(2);
    font.push(1);
    font.push(0);
    font.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
    font.push(2);
    font.extend_from_slice(&encode_wide_string("Calibri"));
    font
}

fn fill_payload(pattern: u32) -> Vec<u8> {
    let mut fill = Vec::new();
    fill.extend_from_slice(&pattern.to_le_bytes());
    fill.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
    fill.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
    fill
}

fn border_payload() -> Vec<u8> {
    let mut border = Vec::new();
    border.push(0);
    for _ in 0..5 {
        border.push(0);
        border.push(0);
        border.extend_from_slice(&encode_color(0, 0, 0, [0, 0, 0, 0]));
    }
    border
}

fn xf_payload(parent: u16, num_fmt: u16, font: u16, fill: u16, border: u16, apply: u8) -> Vec<u8> {
    let mut xf = Vec::new();
    xf.extend_from_slice(&parent.to_le_bytes());
    xf.extend_from_slice(&num_fmt.to_le_bytes());
    xf.extend_from_slice(&font.to_le_bytes());
    xf.extend_from_slice(&fill.to_le_bytes());
    xf.extend_from_slice(&border.to_le_bytes());
    xf.push(0);
    xf.push(0);
    xf.push(0);
    xf.push(0);
    xf.push(apply);
    xf.push(0);
    xf
}

fn build_shared_strings_bin() -> Vec<u8> {
    let mut out = Vec::new();
    let mut begin = Vec::new();
    begin.extend_from_slice(&4u32.to_le_bytes());
    begin.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_BEGIN_SST.as_u16(), &begin));

    out.extend_from_slice(&encode_record(BRT_SST_ITEM.as_u16(), &sst_item("Hello")));
    out.extend_from_slice(&encode_record(BRT_SST_ITEM.as_u16(), &sst_item("World")));
    out.extend_from_slice(&encode_record(BRT_SST_ITEM.as_u16(), &sst_item("Test")));
    out.extend_from_slice(&encode_record(BRT_END_SST.as_u16(), &[]));
    out
}

fn sst_item(value: &str) -> Vec<u8> {
    let mut item = vec![0u8];
    item.extend_from_slice(&encode_wide_string(value));
    item
}

fn build_sheet1_bin() -> Vec<u8> {
    let mut out = Vec::new();

    let mut dimension = Vec::new();
    dimension.extend_from_slice(&0u32.to_le_bytes());
    dimension.extend_from_slice(&1u32.to_le_bytes());
    dimension.extend_from_slice(&0u32.to_le_bytes());
    dimension.extend_from_slice(&4u32.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_WS_DIM.as_u16(), &dimension));

    let mut col_1 = Vec::new();
    col_1.extend_from_slice(&0u32.to_le_bytes());
    col_1.extend_from_slice(&2u32.to_le_bytes());
    col_1.extend_from_slice(&(12u32 * 256).to_le_bytes());
    col_1.extend_from_slice(&0u32.to_le_bytes());
    col_1.extend_from_slice(&0x0002u16.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_COL_INFO.as_u16(), &col_1));

    let mut col_2 = Vec::new();
    col_2.extend_from_slice(&3u32.to_le_bytes());
    col_2.extend_from_slice(&4u32.to_le_bytes());
    col_2.extend_from_slice(&(20u32 * 256).to_le_bytes());
    col_2.extend_from_slice(&1u32.to_le_bytes());
    col_2.extend_from_slice(&0x0002u16.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_COL_INFO.as_u16(), &col_2));

    out.extend_from_slice(&encode_record(BRT_ROW_HDR.as_u16(), &row_hdr(0, 0, 300, 0x2000)));
    out.extend_from_slice(&encode_record(BRT_CELL_REAL.as_u16(), &cell_real(0, 0, 123.25)));
    out.extend_from_slice(&encode_record(BRT_CELL_ISST.as_u16(), &cell_isst(1, 0, 0)));
    out.extend_from_slice(&encode_record(BRT_CELL_BOOL.as_u16(), &cell_bool(2, 1, true)));
    out.extend_from_slice(&encode_record(BRT_CELL_ERROR.as_u16(), &cell_error(3, 0, 0x17)));
    out.extend_from_slice(&encode_record(BRT_CELL_ST.as_u16(), &cell_inline_str(4, 0, "Inline")));

    out.extend_from_slice(&encode_record(BRT_ROW_HDR.as_u16(), &row_hdr(1, 1, 360, 0x2000)));
    out.extend_from_slice(&encode_record(
        BRT_FMLA_NUM.as_u16(),
        &cell_formula_num(0, 1, 3.0, formula_add_1_2()),
    ));
    out.extend_from_slice(&encode_record(BRT_CELL_ISST.as_u16(), &cell_isst(1, 0, 2)));

    let mut merge = Vec::new();
    merge.extend_from_slice(&0u32.to_le_bytes());
    merge.extend_from_slice(&0u32.to_le_bytes());
    merge.extend_from_slice(&0u32.to_le_bytes());
    merge.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_MERGE_CELL.as_u16(), &merge));

    out
}

fn build_sheet2_bin() -> Vec<u8> {
    let mut out = Vec::new();
    let mut dimension = Vec::new();
    dimension.extend_from_slice(&0u32.to_le_bytes());
    dimension.extend_from_slice(&0u32.to_le_bytes());
    dimension.extend_from_slice(&0u32.to_le_bytes());
    dimension.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&encode_record(BRT_WS_DIM.as_u16(), &dimension));
    out.extend_from_slice(&encode_record(BRT_ROW_HDR.as_u16(), &row_hdr(0, 0, 300, 0x2000)));
    out.extend_from_slice(&encode_record(BRT_CELL_ST.as_u16(), &cell_inline_str(0, 0, "Hidden")));
    out
}

fn row_hdr(row: u32, style: u32, miy_rw: u16, flags: u16) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&row.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.extend_from_slice(&miy_rw.to_le_bytes());
    payload.extend_from_slice(&flags.to_le_bytes());
    payload
}

fn cell_real(col: u32, style: u32, value: f64) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&col.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.extend_from_slice(&value.to_le_bytes());
    payload
}

fn cell_isst(col: u32, style: u32, sst_index: u32) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&col.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.extend_from_slice(&sst_index.to_le_bytes());
    payload
}

fn cell_bool(col: u32, style: u32, value: bool) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&col.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.push(if value { 1 } else { 0 });
    payload
}

fn cell_error(col: u32, style: u32, code: u8) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&col.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.push(code);
    payload
}

fn cell_inline_str(col: u32, style: u32, text: &str) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&col.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.extend_from_slice(&encode_wide_string(text));
    payload
}

fn cell_formula_num(col: u32, style: u32, cached: f64, formula: Vec<u8>) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&col.to_le_bytes());
    payload.extend_from_slice(&style.to_le_bytes());
    payload.extend_from_slice(&cached.to_le_bytes());
    payload.extend_from_slice(&0u16.to_le_bytes());
    payload.extend_from_slice(&(formula.len() as u32).to_le_bytes());
    payload.extend_from_slice(&formula);
    payload
}

fn formula_add_1_2() -> Vec<u8> {
    vec![0x1E, 0x01, 0x00, 0x1E, 0x02, 0x00, 0x03]
}

fn formula_area_a1_b2() -> Vec<u8> {
    let mut formula = vec![0x25];
    formula.extend_from_slice(&0u32.to_le_bytes());
    formula.extend_from_slice(&1u32.to_le_bytes());
    formula.extend_from_slice(&encode_col(0, true, true).to_le_bytes());
    formula.extend_from_slice(&encode_col(1, true, true).to_le_bytes());
    formula
}

fn encode_col(col: u16, row_abs: bool, col_abs: bool) -> u16 {
    let mut encoded = col & 0x3FFF;
    if !col_abs {
        encoded |= 0x4000;
    }
    if !row_abs {
        encoded |= 0x8000;
    }
    encoded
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

fn encode_wide_string(value: &str) -> Vec<u8> {
    let utf16 = value.encode_utf16().collect::<Vec<_>>();
    let mut out = Vec::new();
    out.extend_from_slice(&(utf16.len() as u32).to_le_bytes());
    for code_unit in utf16 {
        out.extend_from_slice(&code_unit.to_le_bytes());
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

fn read_part_utf8(pkg: &PackageReader, part: &str) -> String {
    String::from_utf8(pkg.read_part(part).expect("read package part")).expect("utf-8 part")
}

fn unique_test_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("xlsbye-{name}-{nanos}"))
}
