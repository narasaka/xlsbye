use std::io::{Seek, Write};

use xlsbye_core::error::Result;
use xlsbye_opc::package_reader::PackageReader;
use xlsbye_opc::package_writer::PackageWriter;

pub struct PassThrough;

impl PassThrough {
    pub fn copy_parts<W: Write + Seek>(
        reader: &PackageReader,
        writer: &mut PackageWriter<W>,
        parts: &[String],
    ) -> Result<()> {
        for part_name in parts {
            let bytes = reader.read_part(part_name)?;
            writer.write_part(part_name, &bytes)?;
        }
        Ok(())
    }
}
