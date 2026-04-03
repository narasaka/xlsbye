pub const XLSB_WORKBOOK: &str = "application/vnd.ms-excel.sheet.binary.macroEnabled.main";
pub const XLSB_WORKSHEET: &str = "application/vnd.ms-excel.worksheet";
pub const XLSB_STYLES: &str = "application/vnd.ms-excel.styles";
pub const XLSB_SHARED_STRINGS: &str = "application/vnd.ms-excel.sharedStrings";
pub const XLSB_CALC_CHAIN: &str = "application/vnd.ms-excel.calcChain";
pub const XLSB_TABLE: &str = "application/vnd.ms-excel.table";

pub const XLSX_WORKBOOK: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";
pub const XLSM_WORKBOOK: &str = "application/vnd.ms-excel.sheet.macroEnabled.main+xml";
pub const XLSX_WORKSHEET: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml";
pub const XLSX_STYLES: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml";
pub const XLSX_SHARED_STRINGS: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml";
pub const XLSX_TABLE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml";
pub const XLSX_CALC_CHAIN: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.calcChain+xml";

pub const CHART_CT: &str = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
pub const DRAWING_CT: &str =
    "application/vnd.openxmlformats-officedocument.drawing+xml";
pub const THEME_CT: &str = "application/vnd.openxmlformats-officedocument.theme+xml";
pub const VBA_PROJECT_CT: &str = "application/vnd.ms-office.vbaProject";
pub const COMMENTS_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml";
pub const XLSB_COMMENTS_CT: &str = "application/vnd.ms-excel.comments";

pub const PIVOT_TABLE_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotTable+xml";
pub const PIVOT_CACHE_DEF_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml";
pub const PIVOT_CACHE_REC_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheRecords+xml";
pub const XLSB_PIVOT_TABLE_CT: &str = "application/vnd.ms-excel.pivotTable";
pub const XLSB_PIVOT_CACHE_DEF_CT: &str = "application/vnd.ms-excel.pivotCacheDefinition";
pub const XLSB_PIVOT_CACHE_REC_CT: &str = "application/vnd.ms-excel.pivotCacheRecords";

pub const SLICER_CT: &str = "application/vnd.ms-excel.slicer+xml";
pub const SLICER_CACHE_CT: &str = "application/vnd.ms-excel.slicerCache+xml";

pub const EXTERNAL_LINK_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.externalLink+xml";
pub const XLSB_EXTERNAL_LINK_CT: &str = "application/vnd.ms-excel.externalLink";

pub const CHARTSHEET_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.chartsheet+xml";
pub const XLSB_CHARTSHEET_CT: &str = "application/vnd.ms-excel.chartsheet";

pub const SPARKLINE_NS: &str = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";

pub const REL_WORKSHEET: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet";
pub const REL_STYLES: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles";
pub const REL_SHARED_STRINGS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings";
pub const REL_THEME: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme";
pub const REL_CHART: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart";
pub const REL_DRAWING: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing";
pub const REL_IMAGE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
pub const REL_VBA_PROJECT: &str =
    "http://schemas.microsoft.com/office/2006/relationships/vbaProject";
pub const REL_TABLE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/table";
pub const REL_PIVOT_TABLE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable";
pub const REL_PIVOT_CACHE_DEF: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition";
pub const REL_COMMENTS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
pub const REL_EXTERNAL_LINK: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink";
pub const REL_HYPERLINK: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";
pub const REL_CHARTSHEET: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PartCategory {
    BinaryConvert,
    XmlPassThrough,
    BinaryPassThrough,
    Relationship,
    ContentTypes,
}

pub fn categorize_content_type(ct: &str) -> PartCategory {
    match ct {
        XLSB_WORKBOOK => PartCategory::BinaryConvert,
        XLSB_WORKSHEET => PartCategory::BinaryConvert,
        XLSB_STYLES => PartCategory::BinaryConvert,
        XLSB_SHARED_STRINGS => PartCategory::BinaryConvert,
        XLSB_CALC_CHAIN => PartCategory::BinaryConvert,
        XLSB_TABLE => PartCategory::BinaryConvert,
        XLSB_PIVOT_TABLE_CT => PartCategory::BinaryConvert,
        XLSB_PIVOT_CACHE_DEF_CT => PartCategory::BinaryConvert,
        XLSB_PIVOT_CACHE_REC_CT => PartCategory::BinaryConvert,
        XLSB_COMMENTS_CT => PartCategory::BinaryConvert,
        XLSB_EXTERNAL_LINK_CT => PartCategory::BinaryConvert,
        XLSB_CHARTSHEET_CT => PartCategory::BinaryConvert,

        CHART_CT | DRAWING_CT | THEME_CT | SLICER_CT | SLICER_CACHE_CT => {
            PartCategory::XmlPassThrough
        }

        VBA_PROJECT_CT => PartCategory::BinaryPassThrough,

        _ if ct.starts_with("image/") => PartCategory::BinaryPassThrough,

        _ => PartCategory::XmlPassThrough,
    }
}
