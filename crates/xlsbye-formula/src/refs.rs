pub use xlsbye_core::path::col_to_a1;

pub const COL_INDEX_MASK: u16 = 0x3FFF;
pub const COL_RELATIVE_FLAG: u16 = 0x4000;
pub const ROW_RELATIVE_FLAG: u16 = 0x8000;
const SHARED_ROW_BITS: u32 = 20;
const SHARED_COL_BITS: u16 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRefFlags {
    pub row_abs: bool,
    pub col_abs: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AreaRefFlags {
    pub first_row_abs: bool,
    pub first_col_abs: bool,
    pub last_row_abs: bool,
    pub last_col_abs: bool,
}

pub fn decode_col_field(col_field: u16) -> (u16, CellRefFlags) {
    let col = col_field & COL_INDEX_MASK;
    let col_abs = (col_field & COL_RELATIVE_FLAG) == 0;
    let row_abs = (col_field & ROW_RELATIVE_FLAG) == 0;

    (col, CellRefFlags { row_abs, col_abs })
}

pub fn format_cell_ref(row: u32, col: u16, row_abs: bool, col_abs: bool) -> String {
    let mut output = String::new();

    if col_abs {
        output.push('$');
    }
    output.push_str(&col_to_a1(u32::from(col)));

    if row_abs {
        output.push('$');
    }
    output.push_str(&(row + 1).to_string());

    output
}

pub fn format_cell_ref_from_encoded(row: u32, col_field: u16) -> String {
    let (col, flags) = decode_col_field(col_field);
    format_cell_ref(row, col, flags.row_abs, flags.col_abs)
}

pub fn format_area_ref(
    first_row: u32,
    first_col: u16,
    last_row: u32,
    last_col: u16,
    flags: AreaRefFlags,
) -> String {
    let left = format_cell_ref(
        first_row,
        first_col,
        flags.first_row_abs,
        flags.first_col_abs,
    );
    let right = format_cell_ref(last_row, last_col, flags.last_row_abs, flags.last_col_abs);
    format!("{left}:{right}")
}

pub fn format_area_ref_from_encoded(
    first_row: u32,
    first_col_field: u16,
    last_row: u32,
    last_col_field: u16,
) -> String {
    let (first_col, first_flags) = decode_col_field(first_col_field);
    let (last_col, last_flags) = decode_col_field(last_col_field);

    format_area_ref(
        first_row,
        first_col,
        last_row,
        last_col,
        AreaRefFlags {
            first_row_abs: first_flags.row_abs,
            first_col_abs: first_flags.col_abs,
            last_row_abs: last_flags.row_abs,
            last_col_abs: last_flags.col_abs,
        },
    )
}

pub fn format_relative_cell_ref(base_row: u32, base_col: u32, row_delta: i32, col_delta: i16) -> String {
    let row = base_row.checked_add_signed(row_delta).unwrap_or(0);
    let col = base_col.checked_add_signed(i32::from(col_delta)).unwrap_or(0);
    format!("{}{}", col_to_a1(col), row + 1)
}

pub fn format_relative_area_ref(
    base_row: u32,
    base_col: u32,
    first_row_delta: i32,
    first_col_delta: i16,
    last_row_delta: i32,
    last_col_delta: i16,
) -> String {
    let left = format_relative_cell_ref(base_row, base_col, first_row_delta, first_col_delta);
    let right = format_relative_cell_ref(base_row, base_col, last_row_delta, last_col_delta);
    format!("{left}:{right}")
}

pub fn format_shared_cell_ref(base_row: u32, base_col: u32, row_field: u32, col_field: u16) -> String {
    let (col_value, flags) = decode_col_field(col_field);
    let row = if flags.row_abs {
        row_field
    } else {
        base_row
            .checked_add_signed(sign_extend(row_field, SHARED_ROW_BITS))
            .unwrap_or(0)
    };
    let col = if flags.col_abs {
        u32::from(col_value)
    } else {
        base_col
            .checked_add_signed(i32::from(sign_extend_14(col_value)))
            .unwrap_or(0)
    };

    format_cell_ref(row, col as u16, flags.row_abs, flags.col_abs)
}

pub fn format_shared_area_ref(
    base_row: u32,
    base_col: u32,
    first_row_field: u32,
    first_col_field: u16,
    last_row_field: u32,
    last_col_field: u16,
) -> String {
    let left = format_shared_cell_ref(base_row, base_col, first_row_field, first_col_field);
    let right = format_shared_cell_ref(base_row, base_col, last_row_field, last_col_field);
    format!("{left}:{right}")
}

fn sign_extend(value: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((value << shift) as i32) >> shift
}

fn sign_extend_14(value: u16) -> i16 {
    let shift = 16 - SHARED_COL_BITS;
    ((value << shift) as i16) >> shift
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_inverted_relative_bits() {
        let (col, flags) = decode_col_field(0x0000);
        assert_eq!(col, 0);
        assert!(flags.col_abs);
        assert!(flags.row_abs);

        let (col, flags) = decode_col_field(0x4000);
        assert_eq!(col, 0);
        assert!(!flags.col_abs);
        assert!(flags.row_abs);

        let (col, flags) = decode_col_field(0x8000);
        assert_eq!(col, 0);
        assert!(flags.col_abs);
        assert!(!flags.row_abs);

        let (col, flags) = decode_col_field(0xC000);
        assert_eq!(col, 0);
        assert!(!flags.col_abs);
        assert!(!flags.row_abs);
    }

    #[test]
    fn format_mixed_absolute_relative_refs() {
        assert_eq!(format_cell_ref(0, 0, true, true), "$A$1");
        assert_eq!(format_cell_ref(0, 0, true, false), "A$1");
        assert_eq!(format_cell_ref(0, 0, false, true), "$A1");
        assert_eq!(format_cell_ref(0, 0, false, false), "A1");
    }

    #[test]
    fn format_area_from_encoded() {
        assert_eq!(
            format_area_ref_from_encoded(0, 0xC000, 9, 0xC001),
            "A1:B10"
        );
    }

    #[test]
    fn format_relative_refs_from_anchor() {
        assert_eq!(format_relative_cell_ref(5, 3, 0, -2), "B6");
        assert_eq!(format_relative_area_ref(5, 3, 0, -2, 1, 0), "B6:D7");
    }

    #[test]
    fn format_shared_refs_with_signed_offsets_and_mixed_abs() {
        assert_eq!(format_shared_cell_ref(17, 1, 0x000F_FFFF, 0xC000), "B17");
        assert_eq!(format_shared_cell_ref(17, 1, 12, 0x4000), "B$13");
        assert_eq!(format_shared_cell_ref(17, 1, 0x000F_FFFF, 0x8001), "$B17");
    }
}
