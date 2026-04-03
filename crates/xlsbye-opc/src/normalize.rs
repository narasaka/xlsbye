use xlsbye_core::path::{bin_to_xml_path, normalize_opc_path};
use xlsbye_core::rels::TargetMode;

pub fn normalize_part_path(path: &str) -> String {
    let normalized = normalize_opc_path(path);
    normalized.trim_start_matches('/').to_string()
}

pub fn rewrite_part_name(path: &str) -> String {
    bin_to_xml_path(&normalize_part_path(path))
}

pub fn rewrite_relationship_target(target: &str, target_mode: TargetMode) -> String {
    if target_mode == TargetMode::External {
        target.to_string()
    } else {
        let normalized = target.replace('\\', "/");
        bin_to_xml_path(&normalized)
    }
}

pub fn rewrite_relationships_part_name(path: &str) -> String {
    let normalized = normalize_part_path(path);
    if let Some(prefix) = normalized.strip_suffix(".bin.rels") {
        format!("{prefix}.xml.rels")
    } else {
        normalized
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_internal_target() {
        assert_eq!(
            rewrite_relationship_target("worksheets/sheet1.bin", TargetMode::Internal),
            "worksheets/sheet1.xml"
        );
    }

    #[test]
    fn leaves_external_target_unchanged() {
        let target = "https://example.com/sheet1.bin";
        assert_eq!(
            rewrite_relationship_target(target, TargetMode::External),
            target
        );
    }

    #[test]
    fn rewrites_relationships_part_name() {
        assert_eq!(
            rewrite_relationships_part_name("xl/_rels/workbook.bin.rels"),
            "xl/_rels/workbook.xml.rels"
        );
    }
}
