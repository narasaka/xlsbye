pub fn resolve_defined_name<'a>(names: &'a [(String, String)], name_index: u32) -> Option<&'a str> {
    if name_index == 0 {
        return None;
    }

    names
        .get(usize::try_from(name_index - 1).ok()?)
        .map(|(name, _)| name.as_str())
}

pub fn resolve_external_name(
    sheets: &[String],
    names: &[(String, String)],
    ixti: u16,
    name_index: u32,
) -> Option<String> {
    let name = resolve_defined_name(names, name_index)?;
    if let Some(sheet) = sheets.get(usize::from(ixti)) {
        return Some(format!("{}!{name}", quote_sheet_name(sheet)));
    }

    Some(name.to_string())
}

pub fn quote_sheet_name(name: &str) -> String {
    if requires_sheet_quotes(name) {
        let escaped = name.replace('\'', "''");
        format!("'{}'", escaped)
    } else {
        name.to_string()
    }
}

fn requires_sheet_quotes(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }

    !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_defined_names_using_one_based_index() {
        let names = vec![
            ("FirstName".to_string(), "Sheet1!A1".to_string()),
            ("SecondName".to_string(), "Sheet1!B2".to_string()),
        ];

        assert_eq!(resolve_defined_name(&names, 1), Some("FirstName"));
        assert_eq!(resolve_defined_name(&names, 2), Some("SecondName"));
        assert_eq!(resolve_defined_name(&names, 0), None);
        assert_eq!(resolve_defined_name(&names, 3), None);
    }

    #[test]
    fn quotes_sheet_names_for_3d_references() {
        assert_eq!(quote_sheet_name("Sheet1"), "Sheet1");
        assert_eq!(quote_sheet_name("Sales 2024"), "'Sales 2024'");
        assert_eq!(quote_sheet_name("Bob's Data"), "'Bob''s Data'");
    }
}
