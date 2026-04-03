use smallvec::SmallVec;

#[derive(Debug, Clone, PartialEq)]
pub struct CellRef {
    pub row: u32,
    pub col: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RangeRef {
    pub first_row: u32,
    pub last_row: u32,
    pub first_col: u32,
    pub last_col: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableColumn {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedTable {
    pub id: u32,
    pub name: String,
    pub display_name: String,
    pub range: RangeRef,
    pub columns: Vec<TableColumn>,
    pub has_auto_filter: bool,
    pub style_name: Option<String>,
    pub header_row_count: u32,
    pub totals_row_count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comment {
    pub cell_ref: CellRef,
    pub author_index: u32,
    pub text: Vec<RichTextRun>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedComments {
    pub authors: Vec<String>,
    pub comments: Vec<Comment>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedExternalLink {
    pub rel_id: Option<String>,
    pub sheet_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedChartsheet {
    pub drawing_rel_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Blank,
    Bool(bool),
    Number(f64),
    Error(CellError),
    String(String),
    SharedString(u32),
    RichString(Vec<RichTextRun>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct RichTextRun {
    pub font_index: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellError {
    Null,
    DivZero,
    Value,
    Ref,
    Name,
    Num,
    NA,
    GettingData,
}

impl CellError {
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0x00 => Some(Self::Null),
            0x07 => Some(Self::DivZero),
            0x0F => Some(Self::Value),
            0x17 => Some(Self::Ref),
            0x1D => Some(Self::Name),
            0x24 => Some(Self::Num),
            0x2A => Some(Self::NA),
            0x2B => Some(Self::GettingData),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Null => "#NULL!",
            Self::DivZero => "#DIV/0!",
            Self::Value => "#VALUE!",
            Self::Ref => "#REF!",
            Self::Name => "#NAME?",
            Self::Num => "#NUM!",
            Self::NA => "#N/A",
            Self::GettingData => "#GETTING_DATA",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub col: u32,
    pub style_index: u32,
    pub value: CellValue,
    pub formula: Option<String>,
    pub shared_formula_index: Option<u32>,
    pub shared_formula_ref: Option<RangeRef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SheetMeta {
    pub name: String,
    pub sheet_id: u32,
    pub rel_id: String,
    pub state: SheetVisibility,
    pub sheet_type: SheetType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SheetVisibility {
    Visible,
    Hidden,
    VeryHidden,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SheetType {
    Worksheet,
    Chartsheet,
    Dialogsheet,
    Macrosheet,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkbookMeta {
    pub sheets: Vec<SheetMeta>,
    pub formula_sheet_names: Vec<String>,
    pub defined_names: Vec<DefinedName>,
    pub has_vba: bool,
    pub date1904: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefinedName {
    pub name: String,
    pub formula: String,
    pub sheet_index: Option<u32>,
    pub hidden: bool,
}

pub type StyleIndex = u32;
pub type SharedStringIndex = u32;
pub type FontIndex = u16;
pub type FillIndex = u16;
pub type BorderIndex = u16;
pub type NumFmtId = u16;

#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    pub size_twips: u16,
    pub bold: bool,
    pub italic: bool,
    pub underline: UnderlineStyle,
    pub strikethrough: bool,
    pub color: Color,
    pub name: String,
    pub family: u8,
    pub charset: u8,
    pub scheme: FontScheme,
    pub superscript: SuperSub,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum UnderlineStyle {
    #[default]
    None,
    Single,
    Double,
    SingleAccounting,
    DoubleAccounting,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum FontScheme {
    #[default]
    None,
    Major,
    Minor,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SuperSub {
    #[default]
    None,
    Superscript,
    Subscript,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fill {
    pub pattern: PatternFill,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PatternFill {
    None,
    Solid { fg_color: Color, bg_color: Color },
    Pattern { pattern_type: PatternType, fg_color: Color, bg_color: Color },
    Gradient(GradientFill),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PatternType {
    DarkDown,
    DarkGray,
    DarkGrid,
    DarkHorizontal,
    DarkTrellis,
    DarkUp,
    DarkVertical,
    Gray0625,
    Gray125,
    LightDown,
    LightGray,
    LightGrid,
    LightHorizontal,
    LightTrellis,
    LightUp,
    LightVertical,
    MediumGray,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GradientFill {
    pub gradient_type: GradientType,
    pub degree: f64,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub stops: Vec<GradientStop>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GradientType {
    Linear,
    Path,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GradientStop {
    pub position: f64,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Border {
    pub left: BorderSide,
    pub right: BorderSide,
    pub top: BorderSide,
    pub bottom: BorderSide,
    pub diagonal: BorderSide,
    pub diagonal_down: bool,
    pub diagonal_up: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BorderSide {
    pub style: BorderStyle,
    pub color: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum BorderStyle {
    #[default]
    None,
    Thin,
    Medium,
    Dashed,
    Dotted,
    Thick,
    Double,
    Hair,
    MediumDashed,
    DashDot,
    MediumDashDot,
    DashDotDot,
    MediumDashDotDot,
    SlantDashDot,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Color {
    pub color_type: ColorType,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum ColorType {
    #[default]
    Auto,
    Indexed(u32),
    Rgb(u8, u8, u8, u8),
    Theme { theme: u32, tint: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Xf {
    pub num_fmt_id: NumFmtId,
    pub font_id: FontIndex,
    pub fill_id: FillIndex,
    pub border_id: BorderIndex,
    pub xf_id: Option<u32>,
    pub alignment: Alignment,
    pub protection: Protection,
    pub apply_number_format: bool,
    pub apply_font: bool,
    pub apply_fill: bool,
    pub apply_border: bool,
    pub apply_alignment: bool,
    pub apply_protection: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Alignment {
    pub horizontal: HorizontalAlign,
    pub vertical: VerticalAlign,
    pub wrap_text: bool,
    pub shrink_to_fit: bool,
    pub text_rotation: u16,
    pub indent: u8,
    pub reading_order: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum HorizontalAlign {
    #[default]
    General,
    Left,
    Center,
    Right,
    Fill,
    Justify,
    CenterContinuous,
    Distributed,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum VerticalAlign {
    Top,
    Center,
    #[default]
    Bottom,
    Justify,
    Distributed,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Protection {
    pub locked: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NumFmt {
    pub id: NumFmtId,
    pub format_code: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stylesheet {
    pub num_fmts: Vec<NumFmt>,
    pub fonts: Vec<Font>,
    pub fills: Vec<Fill>,
    pub borders: Vec<Border>,
    pub cell_xfs: Vec<Xf>,
    pub cell_style_xfs: Vec<Xf>,
    pub dxfs: Vec<DxfStyle>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DxfStyle {
    pub font: Option<Font>,
    pub fill: Option<Fill>,
    pub border: Option<Border>,
    pub num_fmt: Option<NumFmt>,
    pub alignment: Option<Alignment>,
}

pub type SharedStringTable = Vec<SharedStringEntry>;

#[derive(Debug, Clone, PartialEq)]
pub enum SharedStringEntry {
    Plain(String),
    Rich(Vec<RichTextRun>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeCell {
    pub range: RangeRef,
}

pub type MergeCells = SmallVec<[MergeCell; 8]>;

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnInfo {
    pub min: u32,
    pub max: u32,
    pub width: f64,
    pub style_index: u32,
    pub hidden: bool,
    pub best_fit: bool,
    pub custom_width: bool,
    pub outline_level: u8,
    pub collapsed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RowInfo {
    pub row: u32,
    pub height: f64,
    pub style_index: u32,
    pub hidden: bool,
    pub custom_height: bool,
    pub outline_level: u8,
    pub collapsed: bool,
    pub thick_top: bool,
    pub thick_bottom: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaneInfo {
    pub x_split: f64,
    pub y_split: f64,
    pub top_left_row: u32,
    pub top_left_col: u32,
    pub active_pane: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionInfo {
    pub pane: Option<String>,
    pub active_cell: String,
    pub sqref: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SheetViewInfo {
    pub tab_selected: bool,
    pub show_grid_lines: bool,
    pub top_left_row: u32,
    pub top_left_col: u32,
    pub zoom_scale: Option<u32>,
    pub zoom_scale_normal: Option<u32>,
    pub workbook_view_id: u32,
    pub pane: Option<PaneInfo>,
    pub selections: Vec<SelectionInfo>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SheetFormatInfo {
    pub default_row_height: f64,
    pub outline_level_row: u8,
    pub outline_level_col: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputFormat {
    Xlsx,
    Xlsm,
}
