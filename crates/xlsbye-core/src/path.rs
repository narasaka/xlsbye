pub fn col_to_a1(col: u32) -> String {
    let mut result = String::new();
    let mut c = col;
    loop {
        result.insert(0, (b'A' + (c % 26) as u8) as char);
        if c < 26 {
            break;
        }
        c = c / 26 - 1;
    }
    result
}

pub fn cell_ref_to_a1(row: u32, col: u32) -> String {
    format!("{}{}", col_to_a1(col), row + 1)
}

pub fn range_to_a1(r1: u32, c1: u32, r2: u32, c2: u32) -> String {
    format!("{}:{}", cell_ref_to_a1(r1, c1), cell_ref_to_a1(r2, c2))
}

pub fn normalize_opc_path(path: &str) -> String {
    let p = path.strip_prefix('/').unwrap_or(path);
    p.replace('\\', "/")
}

pub fn bin_to_xml_path(path: &str) -> String {
    if path.ends_with(".bin") {
        format!("{}.xml", &path[..path.len() - 4])
    } else {
        path.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn col_a1_basic() {
        assert_eq!(col_to_a1(0), "A");
        assert_eq!(col_to_a1(1), "B");
        assert_eq!(col_to_a1(25), "Z");
        assert_eq!(col_to_a1(26), "AA");
        assert_eq!(col_to_a1(27), "AB");
        assert_eq!(col_to_a1(701), "ZZ");
        assert_eq!(col_to_a1(702), "AAA");
    }

    #[test]
    fn cell_ref_basic() {
        assert_eq!(cell_ref_to_a1(0, 0), "A1");
        assert_eq!(cell_ref_to_a1(9, 2), "C10");
        assert_eq!(cell_ref_to_a1(0, 26), "AA1");
    }

    #[test]
    fn range_basic() {
        assert_eq!(range_to_a1(0, 0, 2, 2), "A1:C3");
    }

    #[test]
    fn bin_xml_conversion() {
        assert_eq!(bin_to_xml_path("xl/workbook.bin"), "xl/workbook.xml");
        assert_eq!(
            bin_to_xml_path("xl/worksheets/sheet1.bin"),
            "xl/worksheets/sheet1.xml"
        );
        assert_eq!(bin_to_xml_path("xl/theme/theme1.xml"), "xl/theme/theme1.xml");
    }
}
