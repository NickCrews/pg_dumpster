use anyhow::{Context, Result};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

use libpgdump::{ArchiveMetadata, ArchiveReader, CustomReader};

use crate::http_range_reader::HttpRangeReader;

pub enum DumpReader {
    File(File),
    Http(HttpRangeReader),
}

impl Read for DumpReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::File(reader) => reader.read(buf),
            Self::Http(reader) => reader.read(buf),
        }
    }
}

impl Seek for DumpReader {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        match self {
            Self::File(reader) => reader.seek(pos),
            Self::Http(reader) => reader.seek(pos),
        }
    }
}

fn open_dump_reader(source: impl Into<String>) -> Result<DumpReader> {
    let source = source.into();
    if source.starts_with("http://") || source.starts_with("https://") {
        Ok(DumpReader::Http(HttpRangeReader::new(source)))
    } else {
        let file = File::open(Path::new(&source))
            .with_context(|| format!("failed to open dump file {}", source))?;
        Ok(DumpReader::File(file))
    }
}

/// Open a dump for random access to the data of individual entries.
pub fn open_reader(source: impl Into<String>) -> Result<CustomReader<DumpReader>> {
    CustomReader::open(open_dump_reader(source)?).context("failed to read dump header and TOC")
}

/// Read only the header and TOC of a dump.
pub fn read_metadata(source: impl Into<String>) -> Result<ArchiveMetadata> {
    let reader = ArchiveReader::from_reader(open_dump_reader(source)?)
        .context("failed to read dump header and TOC")?;
    Ok(reader.into_metadata())
}

/// The header and TOC of an already-opened dump.
pub fn metadata_of<R: Read + Seek>(reader: &CustomReader<R>) -> ArchiveMetadata {
    ArchiveMetadata {
        header: reader.header().clone(),
        timestamp: reader.timestamp().clone(),
        dbname: reader.dbname().to_string(),
        server_version: reader.server_version().to_string(),
        dump_version: reader.dump_version().to_string(),
        entries: reader.entries().to_vec(),
    }
}
