use thiserror::Error;

#[derive(Debug, Error)]
pub enum XlsByeError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    Zip(String),

    #[error("BIFF12 parse error: {0}")]
    Biff12(String),

    #[error("formula decompilation error: {0}")]
    Formula(String),

    #[error("XML generation error: {0}")]
    Xml(String),

    #[error("unsupported feature: {feature} — this XLSB uses a feature not yet supported by xlsbye")]
    UnsupportedFeature { feature: String },

    #[error("invalid XLSB: {0}")]
    InvalidXlsb(String),

    #[error("OPC package error: {0}")]
    Opc(String),
}

pub type Result<T> = std::result::Result<T, XlsByeError>;
