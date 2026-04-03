use thiserror::Error;
use xlsbye_core::types::CellError;

use crate::ftab::{function_argc, function_name};
use crate::names::{quote_sheet_name, resolve_defined_name, resolve_external_name};
use crate::ptg::{parse_ptg_tokens, PtgParseError, PtgToken};
use crate::refs::{
    format_area_ref_from_encoded, format_cell_ref_from_encoded, format_shared_area_ref,
    format_shared_cell_ref,
};
use crate::stack::DecompileStack;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FormulaContext {
    base_row: u32,
    base_col: u32,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FormulaError {
    #[error("failed to parse Ptg token stream: {0}")]
    Parse(#[from] PtgParseError),

    #[error("formula stack underflow: need {needed} operand(s), have {available}")]
    StackUnderflow { needed: usize, available: usize },

    #[error("formula stack must contain exactly one expression at end, found {len}")]
    InvalidFinalStack { len: usize },

    #[error("unknown function index: {iftab}")]
    UnknownFunctionIndex { iftab: u16 },

    #[error("unknown error literal code: 0x{code:02X}")]
    UnknownErrorCode { code: u8 },

    #[error("unknown name index: {index}")]
    UnknownNameIndex { index: u32 },

    #[error("invalid sheet index: {index}")]
    InvalidSheetIndex { index: u16 },
}

pub fn decompile_formula(
    rgce: &[u8],
    sheets: &[String],
    names: &[(String, String)],
) -> Result<String, FormulaError> {
    decompile_formula_with_context(rgce, sheets, names, None)
}

pub fn decompile_shared_formula(
    rgce: &[u8],
    sheets: &[String],
    names: &[(String, String)],
    base_row: u32,
    base_col: u32,
) -> Result<String, FormulaError> {
    decompile_formula_with_context(
        rgce,
        sheets,
        names,
        Some(FormulaContext { base_row, base_col }),
    )
}

fn decompile_formula_with_context(
    rgce: &[u8],
    sheets: &[String],
    names: &[(String, String)],
    context: Option<FormulaContext>,
) -> Result<String, FormulaError> {
    if rgce.is_empty() {
        return Ok(String::new());
    }

    let tokens = parse_ptg_tokens(rgce)?;
    let mut stack = DecompileStack::default();

    for token in tokens {
        match token {
            PtgToken::Exp { .. } | PtgToken::Tbl { .. } => {
                stack.push(String::new());
            }

            PtgToken::Add => apply_binary_operator(&mut stack, "+")?,
            PtgToken::Sub => apply_binary_operator(&mut stack, "-")?,
            PtgToken::Mul => apply_binary_operator(&mut stack, "*")?,
            PtgToken::Div => apply_binary_operator(&mut stack, "/")?,
            PtgToken::Power => apply_binary_operator(&mut stack, "^")?,
            PtgToken::Concat => apply_binary_operator(&mut stack, "&")?,
            PtgToken::Lt => apply_binary_operator(&mut stack, "<")?,
            PtgToken::Le => apply_binary_operator(&mut stack, "<=")?,
            PtgToken::Eq => apply_binary_operator(&mut stack, "=")?,
            PtgToken::Ge => apply_binary_operator(&mut stack, ">=")?,
            PtgToken::Gt => apply_binary_operator(&mut stack, ">")?,
            PtgToken::Ne => apply_binary_operator(&mut stack, "<>")?,
            PtgToken::Isect => apply_binary_operator(&mut stack, " ")?,
            PtgToken::Union => apply_binary_operator(&mut stack, ",")?,
            PtgToken::Range => apply_binary_operator(&mut stack, ":")?,

            PtgToken::UPlus => stack.apply_unary_prefix("+")?,
            PtgToken::UMinus => stack.apply_unary_prefix("-")?,
            PtgToken::Percent => stack.apply_unary_suffix("%")?,
            PtgToken::Paren => stack.wrap_top("(", ")")?,
            PtgToken::MissArg => stack.push(String::new()),

            PtgToken::Str(value) => stack.push(format_string_literal(&value)),
            PtgToken::Extended(_) => stack.push(String::new()),
            PtgToken::Attr(attr) => {
                if attr.is_sum() {
                    let arg = stack.pop()?;
                    stack.push(format!("SUM({arg})"));
                }
            }
            PtgToken::Err(code) => {
                stack.push(format_error_literal(code)?);
            }
            PtgToken::Bool(value) => {
                stack.push(if value { "TRUE" } else { "FALSE" });
            }
            PtgToken::Int(value) => {
                stack.push(value.to_string());
            }
            PtgToken::Num(value) => {
                stack.push(value.to_string());
            }

            PtgToken::Array { .. } => stack.push("{...}"),
            PtgToken::Func { iftab, .. } => {
                let name = function_name(iftab)
                    .ok_or(FormulaError::UnknownFunctionIndex { iftab })?
                    .to_string();
                let argc = fixed_argc(iftab)?;
                push_function_call(&mut stack, &name, argc)?;
            }
            PtgToken::FuncVar { argc, iftab, .. } => {
                let name = function_name(iftab)
                    .ok_or(FormulaError::UnknownFunctionIndex { iftab })?
                    .to_string();
                push_function_call(&mut stack, &name, usize::from(argc))?;
            }
            PtgToken::Name { name_index, .. } => {
                let name = resolve_defined_name(names, name_index)
                    .ok_or(FormulaError::UnknownNameIndex { index: name_index })?;
                stack.push(name.to_string());
            }
            PtgToken::Ref { row, col, .. } => {
                stack.push(format_cell_ref_from_encoded(row, col));
            }
            PtgToken::RefN { row, col, .. } => {
                if let Some(context) = context {
                    stack.push(format_shared_cell_ref(
                        context.base_row,
                        context.base_col,
                        row,
                        col,
                    ));
                } else {
                    stack.push(format_cell_ref_from_encoded(row, col));
                }
            }
            PtgToken::Area {
                first_row,
                last_row,
                first_col,
                last_col,
                ..
            } => {
                stack.push(format_area_ref_from_encoded(
                    first_row, first_col, last_row, last_col,
                ));
            }
            PtgToken::AreaN {
                first_row,
                last_row,
                first_col,
                last_col,
                ..
            } => {
                if let Some(context) = context {
                    stack.push(format_shared_area_ref(
                        context.base_row,
                        context.base_col,
                        first_row,
                        first_col,
                        last_row,
                        last_col,
                    ));
                } else {
                    stack.push(format_area_ref_from_encoded(
                        first_row, first_col, last_row, last_col,
                    ));
                }
            }
            PtgToken::MemArea { .. } | PtgToken::MemErr { .. } | PtgToken::MemNoMem { .. } => {}
            PtgToken::MemFunc { rgce, .. } => {
                let nested = decompile_formula_with_context(&rgce, sheets, names, context)?;
                stack.push(nested);
            }

            PtgToken::RefErr { .. } | PtgToken::AreaErr { .. } => stack.push("#REF!"),

            PtgToken::NameX {
                ixti, name_index, ..
            } => {
                let resolved = resolve_external_name(sheets, names, ixti, name_index)
                    .ok_or(FormulaError::UnknownNameIndex { index: name_index })?;
                stack.push(resolved);
            }
            PtgToken::Ref3d { ixti, row, col, .. } => {
                let sheet = sheets
                    .get(usize::from(ixti))
                    .ok_or(FormulaError::InvalidSheetIndex { index: ixti })?;
                let cell_ref = format_cell_ref_from_encoded(row, col);
                stack.push(format!("{}!{cell_ref}", quote_sheet_name(sheet)));
            }
            PtgToken::Area3d {
                ixti,
                first_row,
                last_row,
                first_col,
                last_col,
                ..
            } => {
                let sheet = sheets
                    .get(usize::from(ixti))
                    .ok_or(FormulaError::InvalidSheetIndex { index: ixti })?;
                let area_ref =
                    format_area_ref_from_encoded(first_row, first_col, last_row, last_col);
                stack.push(format!("{}!{area_ref}", quote_sheet_name(sheet)));
            }
            PtgToken::RefErr3d { ixti, .. } | PtgToken::AreaErr3d { ixti, .. } => {
                let sheet = sheets
                    .get(usize::from(ixti))
                    .ok_or(FormulaError::InvalidSheetIndex { index: ixti })?;
                stack.push(format!("{}!#REF!", quote_sheet_name(sheet)));
            }
        }
    }

    stack.finish()
}

fn apply_binary_operator(stack: &mut DecompileStack, operator: &str) -> Result<(), FormulaError> {
    let (left, right) = stack.pop2()?;
    stack.push(format!("{left}{operator}{right}"));
    Ok(())
}

fn push_function_call(
    stack: &mut DecompileStack,
    function_name: &str,
    argc: usize,
) -> Result<(), FormulaError> {
    let args = stack.pop_n(argc)?;
    let joined = args.join(",");
    stack.push(format!("{function_name}({joined})"));
    Ok(())
}

fn fixed_argc(iftab: u16) -> Result<usize, FormulaError> {
    let argc = function_argc(iftab).ok_or(FormulaError::UnknownFunctionIndex { iftab })?;

    if argc >= 128 {
        return Ok(1);
    }

    Ok(usize::from(argc))
}

fn format_string_literal(value: &str) -> String {
    let escaped = value.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn format_error_literal(code: u8) -> Result<&'static str, FormulaError> {
    CellError::from_code(code)
        .map(|err| err.as_str())
        .ok_or(FormulaError::UnknownErrorCode { code })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_u16(buf: &mut Vec<u8>, value: u16) {
        buf.extend(value.to_le_bytes());
    }

    fn push_u32(buf: &mut Vec<u8>, value: u32) {
        buf.extend(value.to_le_bytes());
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

    #[test]
    fn decompile_formula_snapshots() {
        let sheets = vec!["Sheet1".to_string(), "Data Sheet".to_string()];
        let names = vec![("LocalName".to_string(), "Sheet1!A1".to_string())];

        let mut simple = vec![0x1E];
        push_u16(&mut simple, 1);
        simple.push(0x1E);
        push_u16(&mut simple, 2);
        simple.push(0x03);

        let mut sum_area = vec![0x25];
        push_u32(&mut sum_area, 0);
        push_u32(&mut sum_area, 9);
        push_u16(&mut sum_area, encode_col(0, false, false));
        push_u16(&mut sum_area, encode_col(1, false, false));
        sum_area.push(0x21);
        push_u16(&mut sum_area, 4);

        let mut nested_if = vec![0x24];
        push_u32(&mut nested_if, 0);
        push_u16(&mut nested_if, encode_col(0, false, false));
        nested_if.push(0x1E);
        push_u16(&mut nested_if, 5);
        nested_if.push(0x0D);
        nested_if.push(0x25);
        push_u32(&mut nested_if, 0);
        push_u32(&mut nested_if, 9);
        push_u16(&mut nested_if, encode_col(1, false, false));
        push_u16(&mut nested_if, encode_col(1, false, false));
        nested_if.push(0x21);
        push_u16(&mut nested_if, 4);
        nested_if.push(0x1E);
        push_u16(&mut nested_if, 0);
        nested_if.push(0x21);
        push_u16(&mut nested_if, 1);

        let mut ref3d = vec![0x3A];
        push_u16(&mut ref3d, 0);
        push_u32(&mut ref3d, 0);
        push_u16(&mut ref3d, encode_col(0, false, false));

        let mut strings_bools_errors = vec![0x17];
        push_u16(&mut strings_bools_errors, 5);
        strings_bools_errors.extend([b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0]);
        strings_bools_errors.push(0x1D);
        strings_bools_errors.push(1);
        strings_bools_errors.push(0x08);
        strings_bools_errors.push(0x1C);
        strings_bools_errors.push(0x17);
        strings_bools_errors.push(0x08);

        let mut unary = vec![0x1E];
        push_u16(&mut unary, 50);
        unary.push(0x14);
        unary.push(0x13);

        let mut missing = vec![0x16, 0x1E];
        push_u16(&mut missing, 1);
        missing.push(0x22);
        missing.push(2);
        push_u16(&mut missing, 4);

        let mut named = vec![0x23];
        push_u32(&mut named, 1);

        let mut named_x = vec![0x39];
        push_u16(&mut named_x, 1);
        push_u32(&mut named_x, 1);

        let output = [
            (
                "simple_arithmetic",
                decompile_formula(&simple, &sheets, &names).expect("simple arithmetic formula"),
            ),
            (
                "sum_area",
                decompile_formula(&sum_area, &sheets, &names).expect("sum area formula"),
            ),
            (
                "nested_if",
                decompile_formula(&nested_if, &sheets, &names).expect("nested if formula"),
            ),
            (
                "ref_3d",
                decompile_formula(&ref3d, &sheets, &names).expect("3d ref formula"),
            ),
            (
                "string_bool_error",
                decompile_formula(&strings_bools_errors, &sheets, &names)
                    .expect("string bool error formula"),
            ),
            (
                "unary_minus_percent",
                decompile_formula(&unary, &sheets, &names).expect("unary formula"),
            ),
            (
                "missing_arg",
                decompile_formula(&missing, &sheets, &names).expect("missing arg formula"),
            ),
            (
                "name",
                decompile_formula(&named, &sheets, &names).expect("name formula"),
            ),
            (
                "namex",
                decompile_formula(&named_x, &sheets, &names).expect("namex formula"),
            ),
        ];

        let mut snapshot = String::new();
        for (label, formula) in output {
            snapshot.push_str(label);
            snapshot.push_str(": ");
            snapshot.push_str(&formula);
            snapshot.push('\n');
        }

        insta::assert_snapshot!(snapshot, @r###"
        simple_arithmetic: 1+2
        sum_area: SUM(A1:B10)
        nested_if: IF(A1>5,SUM(B1:B10),0)
        ref_3d: Sheet1!A1
        string_bool_error: "Hello"&TRUE&#REF!
        unary_minus_percent: -50%
        missing_arg: SUM(,1)
        name: LocalName
        namex: 'Data Sheet'!LocalName
        "###);
    }
}
