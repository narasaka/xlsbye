use std::char::decode_utf16;

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PtgClass {
    Reference,
    Value,
    Array,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtgAttrToken {
    pub subtype: u8,
    pub data: Vec<u8>,
}

impl PtgAttrToken {
    pub fn is_sum(&self) -> bool {
        self.subtype == 0x10
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtgExtendedToken {
    pub subtype: u8,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PtgToken {
    Exp { data: [u8; 4] },
    Tbl { data: [u8; 4] },

    Add,
    Sub,
    Mul,
    Div,
    Power,
    Concat,
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
    Ne,
    Isect,
    Union,
    Range,

    UPlus,
    UMinus,
    Percent,
    Paren,
    MissArg,

    Str(String),
    Extended(PtgExtendedToken),
    Attr(PtgAttrToken),
    Err(u8),
    Bool(bool),
    Int(u16),
    Num(f64),

    Array { class: PtgClass, data: [u8; 14] },
    Func { class: PtgClass, iftab: u16 },
    FuncVar { class: PtgClass, argc: u8, iftab: u16 },
    Name { class: PtgClass, name_index: u32 },
    Ref {
        class: PtgClass,
        row: u32,
        col: u16,
    },
    Area {
        class: PtgClass,
        first_row: u32,
        last_row: u32,
        first_col: u16,
        last_col: u16,
    },
    MemArea {
        class: PtgClass,
        reserved: u32,
        cce: u16,
    },
    MemErr {
        class: PtgClass,
        reserved: u32,
        cce: u16,
    },
    MemNoMem {
        class: PtgClass,
        reserved: u32,
        cce: u16,
    },
    MemFunc {
        class: PtgClass,
        rgce: Vec<u8>,
    },
    RefN {
        class: PtgClass,
        row: u32,
        col: u16,
    },
    AreaN {
        class: PtgClass,
        first_row: u32,
        last_row: u32,
        first_col: u16,
        last_col: u16,
    },
    RefErr {
        class: PtgClass,
        data: [u8; 6],
    },
    AreaErr {
        class: PtgClass,
        data: [u8; 12],
    },
    NameX {
        class: PtgClass,
        ixti: u16,
        name_index: u32,
    },
    Ref3d {
        class: PtgClass,
        ixti: u16,
        row: u32,
        col: u16,
    },
    Area3d {
        class: PtgClass,
        ixti: u16,
        first_row: u32,
        last_row: u32,
        first_col: u16,
        last_col: u16,
    },
    RefErr3d {
        class: PtgClass,
        ixti: u16,
        data: [u8; 6],
    },
    AreaErr3d {
        class: PtgClass,
        ixti: u16,
        data: [u8; 12],
    },
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PtgParseError {
    #[error(
        "unexpected EOF while reading {context}: need {needed} byte(s), have {remaining} byte(s)"
    )]
    UnexpectedEof {
        context: &'static str,
        needed: usize,
        remaining: usize,
    },

    #[error("unknown Ptg opcode 0x{opcode:02X} at byte offset {offset}")]
    UnknownOpcode { opcode: u8, offset: usize },

    #[error("unknown PtgAttr subtype 0x{subtype:02X} at byte offset {offset}")]
    UnknownAttrSubtype { subtype: u8, offset: usize },

    #[error("unknown PtgExtended subtype 0x{subtype:02X} at byte offset {offset}")]
    UnknownExtendedSubtype { subtype: u8, offset: usize },

    #[error("invalid UTF-16 string payload: {reason}")]
    InvalidUtf16 { reason: String },

    #[error("string payload length overflow")]
    LengthOverflow,
}

pub fn parse_ptg_tokens(rgce: &[u8]) -> Result<Vec<PtgToken>, PtgParseError> {
    let mut parser = PtgParser { rgce, pos: 0 };
    let mut tokens = Vec::new();

    while !parser.is_eof() {
        tokens.push(parser.parse_next()?);
    }

    Ok(tokens)
}

struct PtgParser<'a> {
    rgce: &'a [u8],
    pos: usize,
}

impl<'a> PtgParser<'a> {
    fn is_eof(&self) -> bool {
        self.pos >= self.rgce.len()
    }

    fn parse_next(&mut self) -> Result<PtgToken, PtgParseError> {
        let opcode_offset = self.pos;
        let opcode = self.read_u8("Ptg opcode")?;

        let token = match opcode {
            0x01 => PtgToken::Exp {
                data: self.read_array("PtgExp data")?,
            },
            0x02 => PtgToken::Tbl {
                data: self.read_array("PtgTbl data")?,
            },

            0x03 => PtgToken::Add,
            0x04 => PtgToken::Sub,
            0x05 => PtgToken::Mul,
            0x06 => PtgToken::Div,
            0x07 => PtgToken::Power,
            0x08 => PtgToken::Concat,
            0x09 => PtgToken::Lt,
            0x0A => PtgToken::Le,
            0x0B => PtgToken::Eq,
            0x0C => PtgToken::Ge,
            0x0D => PtgToken::Gt,
            0x0E => PtgToken::Ne,
            0x0F => PtgToken::Isect,
            0x10 => PtgToken::Union,
            0x11 => PtgToken::Range,

            0x12 => PtgToken::UPlus,
            0x13 => PtgToken::UMinus,
            0x14 => PtgToken::Percent,
            0x15 => PtgToken::Paren,
            0x16 => PtgToken::MissArg,

            0x17 => {
                let cch = self.read_u16("PtgStr.cch")? as usize;
                let utf16_len = cch.checked_mul(2).ok_or(PtgParseError::LengthOverflow)?;
                let payload = self.read_slice(utf16_len, "PtgStr UTF-16 payload")?;
                let text = decode_utf16le(payload)?;
                PtgToken::Str(text)
            }
            0x18 => {
                let subtype_offset = self.pos;
                let subtype = self.read_u8("PtgExtended subtype")?;
                let payload_len = match subtype {
                    0x19 => 12,
                    0x1D => 4,
                    _ => {
                        return Err(PtgParseError::UnknownExtendedSubtype {
                            subtype,
                            offset: subtype_offset,
                        })
                    }
                };
                let data = self.read_vec(payload_len, "PtgExtended payload")?;
                PtgToken::Extended(PtgExtendedToken { subtype, data })
            }
            0x19 => {
                let subtype_offset = self.pos;
                let subtype = self.read_u8("PtgAttr subtype")?;
                let data = if subtype == 0x04 {
                    // PtgAttrChoose (the CHOOSE jump table) is variable length:
                    // wCce (u16) branch count, then (wCce+1) u16 jump offsets. A
                    // fixed size under-reads and desyncs the whole token stream.
                    let wcce = self.read_u16("PtgAttrChoose wCce")? as usize;
                    let table_len = wcce
                        .checked_add(1)
                        .and_then(|entries| entries.checked_mul(2))
                        .ok_or(PtgParseError::LengthOverflow)?;
                    let table = self.read_slice(table_len, "PtgAttrChoose jump table")?;
                    let mut data = Vec::with_capacity(2 + table_len);
                    data.extend_from_slice(&(wcce as u16).to_le_bytes());
                    data.extend_from_slice(table);
                    data
                } else {
                    let payload_len = match subtype {
                        0x01 | 0x02 | 0x08 | 0x10 | 0x20 | 0x21 | 0x40 | 0x41 | 0x80 => 2,
                        _ => {
                            return Err(PtgParseError::UnknownAttrSubtype {
                                subtype,
                                offset: subtype_offset,
                            })
                        }
                    };
                    self.read_vec(payload_len, "PtgAttr payload")?
                };
                PtgToken::Attr(PtgAttrToken { subtype, data })
            }

            0x1C => PtgToken::Err(self.read_u8("PtgErr code")?),
            0x1D => PtgToken::Bool(self.read_u8("PtgBool value")? != 0),
            0x1E => PtgToken::Int(self.read_u16("PtgInt value")?),
            0x1F => PtgToken::Num(self.read_f64("PtgNum value")?),

            op if matches_class(op, 0x20, 0x40, 0x60) => {
                let class = class_from_opcode(op, 0x20, 0x40, 0x60, opcode_offset)?;
                PtgToken::Array {
                    class,
                    data: self.read_array("PtgArray payload")?,
                }
            }
            op if matches_class(op, 0x21, 0x41, 0x61) => {
                let class = class_from_opcode(op, 0x21, 0x41, 0x61, opcode_offset)?;
                PtgToken::Func {
                    class,
                    iftab: self.read_u16("PtgFunc iftab")?,
                }
            }
            op if matches_class(op, 0x22, 0x42, 0x62) => {
                let class = class_from_opcode(op, 0x22, 0x42, 0x62, opcode_offset)?;
                let argc = self.read_u8("PtgFuncVar argc")?;
                let iftab = self.read_u16("PtgFuncVar iftab")?;
                PtgToken::FuncVar { class, argc, iftab }
            }
            op if matches_class(op, 0x23, 0x43, 0x63) => {
                let class = class_from_opcode(op, 0x23, 0x43, 0x63, opcode_offset)?;
                PtgToken::Name {
                    class,
                    name_index: self.read_u32("PtgName index")?,
                }
            }
            op if matches_class(op, 0x24, 0x44, 0x64) => {
                let class = class_from_opcode(op, 0x24, 0x44, 0x64, opcode_offset)?;
                let row = self.read_u32("PtgRef row")?;
                let col = self.read_u16("PtgRef col")?;
                PtgToken::Ref { class, row, col }
            }
            op if matches_class(op, 0x25, 0x45, 0x65) => {
                let class = class_from_opcode(op, 0x25, 0x45, 0x65, opcode_offset)?;
                let first_row = self.read_u32("PtgArea first_row")?;
                let last_row = self.read_u32("PtgArea last_row")?;
                let first_col = self.read_u16("PtgArea first_col")?;
                let last_col = self.read_u16("PtgArea last_col")?;
                PtgToken::Area {
                    class,
                    first_row,
                    last_row,
                    first_col,
                    last_col,
                }
            }
            op if matches_class(op, 0x26, 0x46, 0x66) => {
                let class = class_from_opcode(op, 0x26, 0x46, 0x66, opcode_offset)?;
                let reserved = self.read_u32("PtgMemArea reserved")?;
                let cce = self.read_u16("PtgMemArea cce")?;
                PtgToken::MemArea {
                    class,
                    reserved,
                    cce,
                }
            }
            op if matches_class(op, 0x27, 0x47, 0x67) => {
                let class = class_from_opcode(op, 0x27, 0x47, 0x67, opcode_offset)?;
                let reserved = self.read_u32("PtgMemErr reserved")?;
                let cce = self.read_u16("PtgMemErr cce")?;
                PtgToken::MemErr {
                    class,
                    reserved,
                    cce,
                }
            }
            op if matches_class(op, 0x28, 0x48, 0x68) => {
                let class = class_from_opcode(op, 0x28, 0x48, 0x68, opcode_offset)?;
                let reserved = self.read_u32("PtgMemNoMem reserved")?;
                let cce = self.read_u16("PtgMemNoMem cce")?;
                PtgToken::MemNoMem {
                    class,
                    reserved,
                    cce,
                }
            }
            op if matches_class(op, 0x29, 0x49, 0x69) => {
                let class = class_from_opcode(op, 0x29, 0x49, 0x69, opcode_offset)?;
                let cce = usize::from(self.read_u16("PtgMemFunc cce")?);
                let rgce = self.read_vec(cce, "PtgMemFunc nested rgce")?;
                PtgToken::MemFunc { class, rgce }
            }

            op if matches_class(op, 0x2A, 0x4A, 0x6A) => {
                let class = class_from_opcode(op, 0x2A, 0x4A, 0x6A, opcode_offset)?;
                PtgToken::RefErr {
                    class,
                    data: self.read_array("PtgRefErr payload")?,
                }
            }
            op if matches_class(op, 0x2B, 0x4B, 0x6B) => {
                let class = class_from_opcode(op, 0x2B, 0x4B, 0x6B, opcode_offset)?;
                PtgToken::AreaErr {
                    class,
                    data: self.read_array("PtgAreaErr payload")?,
                }
            }

            op if matches_class(op, 0x2C, 0x4C, 0x6C) => {
                let class = class_from_opcode(op, 0x2C, 0x4C, 0x6C, opcode_offset)?;
                let row = self.read_u32("PtgRefN row")?;
                let col = self.read_u16("PtgRefN col")?;
                PtgToken::RefN { class, row, col }
            }
            op if matches_class(op, 0x2D, 0x4D, 0x6D) => {
                let class = class_from_opcode(op, 0x2D, 0x4D, 0x6D, opcode_offset)?;
                let first_row = self.read_u32("PtgAreaN first_row")?;
                let last_row = self.read_u32("PtgAreaN last_row")?;
                let first_col = self.read_u16("PtgAreaN first_col")?;
                let last_col = self.read_u16("PtgAreaN last_col")?;
                PtgToken::AreaN {
                    class,
                    first_row,
                    last_row,
                    first_col,
                    last_col,
                }
            }

            op if matches_class(op, 0x39, 0x59, 0x79) => {
                let class = class_from_opcode(op, 0x39, 0x59, 0x79, opcode_offset)?;
                let ixti = self.read_u16("PtgNameX ixti")?;
                let name_index = self.read_u32("PtgNameX index")?;
                PtgToken::NameX {
                    class,
                    ixti,
                    name_index,
                }
            }
            op if matches_class(op, 0x3A, 0x5A, 0x7A) => {
                let class = class_from_opcode(op, 0x3A, 0x5A, 0x7A, opcode_offset)?;
                let ixti = self.read_u16("PtgRef3d ixti")?;
                let row = self.read_u32("PtgRef3d row")?;
                let col = self.read_u16("PtgRef3d col")?;
                PtgToken::Ref3d {
                    class,
                    ixti,
                    row,
                    col,
                }
            }
            op if matches_class(op, 0x3B, 0x5B, 0x7B) => {
                let class = class_from_opcode(op, 0x3B, 0x5B, 0x7B, opcode_offset)?;
                let ixti = self.read_u16("PtgArea3d ixti")?;
                let first_row = self.read_u32("PtgArea3d first_row")?;
                let last_row = self.read_u32("PtgArea3d last_row")?;
                let first_col = self.read_u16("PtgArea3d first_col")?;
                let last_col = self.read_u16("PtgArea3d last_col")?;
                PtgToken::Area3d {
                    class,
                    ixti,
                    first_row,
                    last_row,
                    first_col,
                    last_col,
                }
            }
            op if matches_class(op, 0x3C, 0x5C, 0x7C) => {
                let class = class_from_opcode(op, 0x3C, 0x5C, 0x7C, opcode_offset)?;
                let ixti = self.read_u16("PtgRefErr3d ixti")?;
                let data = self.read_array("PtgRefErr3d payload")?;
                PtgToken::RefErr3d { class, ixti, data }
            }
            op if matches_class(op, 0x3D, 0x5D, 0x7D) => {
                let class = class_from_opcode(op, 0x3D, 0x5D, 0x7D, opcode_offset)?;
                let ixti = self.read_u16("PtgAreaErr3d ixti")?;
                let data = self.read_array("PtgAreaErr3d payload")?;
                PtgToken::AreaErr3d { class, ixti, data }
            }

            _ => {
                return Err(PtgParseError::UnknownOpcode {
                    opcode,
                    offset: opcode_offset,
                })
            }
        };

        Ok(token)
    }

    fn read_u8(&mut self, context: &'static str) -> Result<u8, PtgParseError> {
        let bytes = self.read_slice(1, context)?;
        Ok(bytes[0])
    }

    fn read_u16(&mut self, context: &'static str) -> Result<u16, PtgParseError> {
        let bytes = self.read_slice(2, context)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn read_u32(&mut self, context: &'static str) -> Result<u32, PtgParseError> {
        let bytes = self.read_slice(4, context)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn read_f64(&mut self, context: &'static str) -> Result<f64, PtgParseError> {
        let bytes = self.read_slice(8, context)?;
        Ok(f64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn read_vec(&mut self, len: usize, context: &'static str) -> Result<Vec<u8>, PtgParseError> {
        Ok(self.read_slice(len, context)?.to_vec())
    }

    fn read_array<const N: usize>(
        &mut self,
        context: &'static str,
    ) -> Result<[u8; N], PtgParseError> {
        let bytes = self.read_slice(N, context)?;
        let mut out = [0u8; N];
        out.copy_from_slice(bytes);
        Ok(out)
    }

    fn read_slice(&mut self, len: usize, context: &'static str) -> Result<&'a [u8], PtgParseError> {
        let remaining = self.rgce.len().saturating_sub(self.pos);
        if remaining < len {
            return Err(PtgParseError::UnexpectedEof {
                context,
                needed: len,
                remaining,
            });
        }

        let start = self.pos;
        let end = start + len;
        self.pos = end;
        Ok(&self.rgce[start..end])
    }
}

fn decode_utf16le(bytes: &[u8]) -> Result<String, PtgParseError> {
    if bytes.len() % 2 != 0 {
        return Err(PtgParseError::InvalidUtf16 {
            reason: "odd number of UTF-16 bytes".to_string(),
        });
    }

    let mut words = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks_exact(2) {
        words.push(u16::from_le_bytes([chunk[0], chunk[1]]));
    }

    let mut result = String::new();
    for item in decode_utf16(words.into_iter()) {
        match item {
            Ok(ch) => result.push(ch),
            Err(_) => {
                return Err(PtgParseError::InvalidUtf16 {
                    reason: "invalid UTF-16 surrogate pair".to_string(),
                })
            }
        }
    }

    Ok(result)
}

fn matches_class(opcode: u8, reference: u8, value: u8, array: u8) -> bool {
    opcode == reference || opcode == value || opcode == array
}

fn class_from_opcode(
    opcode: u8,
    reference: u8,
    value: u8,
    array: u8,
    offset: usize,
) -> Result<PtgClass, PtgParseError> {
    if opcode == reference {
        return Ok(PtgClass::Reference);
    }
    if opcode == value {
        return Ok(PtgClass::Value);
    }
    if opcode == array {
        return Ok(PtgClass::Array);
    }

    Err(PtgParseError::UnknownOpcode { opcode, offset })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_arithmetic_tokens() {
        let rgce = [0x1E, 0x01, 0x00, 0x1E, 0x02, 0x00, 0x03];
        let tokens = parse_ptg_tokens(&rgce).expect("arithmetic rgce should parse");

        assert_eq!(
            tokens,
            vec![PtgToken::Int(1), PtgToken::Int(2), PtgToken::Add]
        );
    }


    #[test]
    fn parse_attr_choose_reads_variable_jump_table() {
        // Regression: PtgAttrChoose (the CHOOSE jump table) is variable length —
        // grbit(1) + wCce(u16) + (wCce+1) u16 offsets — not a fixed payload. If
        // its length is miscomputed the parser desyncs and misreads whatever
        // follows. Here a 2-branch CHOOSE is framed by ordinary tokens whose
        // exact values only survive if the jump table is skipped correctly.
        let rgce = [
            0x1E, 0x03, 0x00, // PtgInt(3)   — the CHOOSE index
            // PtgAttrChoose: grbit=0x04, wCce=2, then (2+1) u16 jump offsets
            0x19, 0x04, 0x02, 0x00, 0xAA, 0xAA, 0xBB, 0xBB, 0xCC, 0xCC,
            0x1E, 0x0A, 0x00, // PtgInt(10)  — branch 1
            0x1E, 0x14, 0x00, // PtgInt(20)  — branch 2
            0x42, 0x03, 0x64, 0x00, // PtgFuncVar CHOOSE (cparams=3, iftab=100)
        ];

        let tokens = parse_ptg_tokens(&rgce).expect("PtgAttrChoose rgce should parse");

        assert_eq!(tokens.len(), 5);
        assert_eq!(tokens[0], PtgToken::Int(3));
        assert!(matches!(&tokens[1], PtgToken::Attr(attr) if attr.subtype == 0x04));
        assert_eq!(tokens[2], PtgToken::Int(10));
        assert_eq!(tokens[3], PtgToken::Int(20));
        assert!(matches!(
            tokens[4],
            PtgToken::FuncVar { iftab: 100, argc: 3, .. }
        ));
    }

    #[test]
    fn parse_core_reference_tokens_snapshot() {
        let rgce = [
            0x24, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0,
            0x25, 0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x01,
            0xC0,
            0x21, 0x04, 0x00,
        ];

        let tokens = parse_ptg_tokens(&rgce).expect("reference tokens should parse");

        insta::assert_debug_snapshot!(tokens, @r###"
        [
            Ref {
                class: Reference,
                row: 0,
                col: 49152,
            },
            Area {
                class: Reference,
                first_row: 0,
                last_row: 9,
                first_col: 49152,
                last_col: 49153,
            },
            Func {
                class: Reference,
                iftab: 4,
            },
        ]
        "###);
    }
}
