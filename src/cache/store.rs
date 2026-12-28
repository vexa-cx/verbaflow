//! Append-only log: the on-disk format, recovery and atomic rewrites.
//!
//! ```text
//! header : magic[8] | n u8 | n * (symbol[8], len u8) | xxh3_64 u64
//! record : xxh3_64 u64 | key[32] | expires i64 | raw u32 | len u32 | codec u8 | payload[len]
//! ```
//! All integers are little-endian. The checksum covers everything after it.

use super::{
    Entry,
    codec::{self, Compression, MAX_VALUE, Table},
};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};
use xxhash_rust::xxh3::{Xxh3, xxh3_64};

const MAGIC: &[u8; 8] = b"TXVAULT\x01";
/// Record header size including the checksum.
const HEAD: usize = 8 + 32 + 8 + 4 + 4 + 1;
const TOMBSTONE: u8 = 255;

pub(crate) type DiskRows = HashMap<[u8; 32], Arc<Entry>>;

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Takes the exclusive lock guarding `path`. Released when the file is dropped.
pub(crate) fn lock(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(sibling(path, ".lock"))?;
    file.try_lock()?;
    Ok(file)
}

fn record_head(key: &[u8; 32], expires: i64, raw: u32, codec: u8, payload: &[u8]) -> [u8; HEAD] {
    let mut head = [0; HEAD];
    head[8..40].copy_from_slice(key);
    head[40..48].copy_from_slice(&expires.to_le_bytes());
    head[48..52].copy_from_slice(&raw.to_le_bytes());
    // Payloads never exceed MAX_VALUE, so the length fits in u32.
    head[52..56].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    head[56] = codec;
    let mut hash = Xxh3::new();
    hash.update(&head[8..]);
    hash.update(payload);
    head[..8].copy_from_slice(&hash.digest().to_le_bytes());
    head
}

/// The open log. Each record is handed to the OS in one `write_all`.
pub(crate) struct Log {
    file: File,
    end: u64,
    buf: Vec<u8>,
    broken: bool,
}

impl Log {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new().append(true).open(path)?;
        Self::from_file(file)
    }

    fn from_file(file: File) -> io::Result<Self> {
        let end = file.metadata()?.len();
        Ok(Self {
            file,
            end,
            buf: Vec::new(),
            broken: false,
        })
    }

    pub(crate) fn put(&mut self, key: &[u8; 32], e: &Entry) -> io::Result<()> {
        let head = record_head(key, e.expires, e.raw, e.codec as u8, &e.data);
        self.append(&head, &e.data)
    }

    pub(crate) fn delete(&mut self, key: &[u8; 32]) -> io::Result<()> {
        let head = record_head(key, 0, 0, TOMBSTONE, &[]);
        self.append(&head, &[])
    }

    fn append(&mut self, head: &[u8], payload: &[u8]) -> io::Result<()> {
        if self.broken {
            return Err(io::Error::other(
                "log unusable after a failed write; reopen it",
            ));
        }
        self.buf.clear();
        self.buf.extend_from_slice(head);
        self.buf.extend_from_slice(payload);
        if let Err(error) = self.file.write_all(&self.buf) {
            // Drop the partial record so later appends stay readable.
            self.broken = self.file.set_len(self.end).is_err();
            return Err(error);
        }
        self.end += self.buf.len() as u64;
        if self.buf.capacity() > 1 << 20 {
            self.buf = Vec::new();
        }
        Ok(())
    }

    pub(crate) fn sync(&self) -> io::Result<()> {
        self.file.sync_data()
    }
}

/// Atomically replaces `path` with a compact log holding exactly `rows`.
pub(crate) fn write_snapshot<'a>(
    path: &Path,
    rows: impl Iterator<Item = (&'a [u8; 32], &'a Entry)>,
) -> io::Result<Log> {
    let tmp = sibling(path, ".tmp");
    let file = OpenOptions::new().create(true).append(true).open(&tmp)?;
    file.set_len(0)?;
    let mut out = BufWriter::with_capacity(1 << 16, file);

    let table = codec::table();
    let mut header = MAGIC.to_vec();
    header.push(table.symbols.len() as u8);
    for (symbol, len) in table.symbols.iter().zip(&table.lengths) {
        header.extend_from_slice(symbol);
        header.push(*len);
    }
    header.extend_from_slice(&xxh3_64(&header).to_le_bytes());
    out.write_all(&header)?;

    for (key, e) in rows {
        out.write_all(&record_head(key, e.expires, e.raw, e.codec as u8, &e.data))?;
        out.write_all(&e.data)?;
    }
    let file = out.into_inner().map_err(io::IntoInnerError::into_error)?;
    file.sync_all()?;
    fs::rename(&tmp, path)?;
    // Make the rename durable. Not every platform can open a directory.
    #[cfg(unix)]
    {
        let dir = path.parent().filter(|p| !p.as_os_str().is_empty());
        File::open(dir.unwrap_or(Path::new(".")))?.sync_all()?;
    }
    // The handle still refers to the renamed file.
    Log::from_file(file)
}

fn read_header(input: &mut impl Read) -> io::Result<(Table, u64)> {
    let mut header = vec![0; 9];
    input.read_exact(&mut header)?;
    if &header[..8] != MAGIC {
        return Err(invalid("not a textvault file"));
    }
    let n = usize::from(header[8]);
    header.resize(9 + n * 9 + 8, 0);
    input.read_exact(&mut header[9..])?;
    let (body, sum) = header.split_at(9 + n * 9);
    if xxh3_64(body).to_le_bytes() != sum {
        return Err(invalid("damaged file header"));
    }
    let mut table = Table {
        symbols: Vec::with_capacity(n),
        lengths: Vec::with_capacity(n),
    };
    for chunk in body[9..].chunks_exact(9) {
        let mut symbol = [0; 8];
        symbol.copy_from_slice(&chunk[..8]);
        if !(1..=8).contains(&chunk[8]) {
            return Err(invalid("damaged symbol table"));
        }
        table.symbols.push(symbol);
        table.lengths.push(chunk[8]);
    }
    Ok((table, header.len() as u64))
}

fn le<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(bytes);
    out
}

pub(crate) struct Loaded {
    pub(crate) rows: DiskRows,
    /// The file is missing, damaged, outdated or mostly garbage.
    pub(crate) rewrite: bool,
}

/// Replays the log. Stops at the first torn or damaged record.
pub(crate) fn load(path: &Path, now: i64) -> io::Result<Loaded> {
    let empty = Loaded {
        rows: DiskRows::new(),
        rewrite: true,
    };
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(empty),
        Err(e) => return Err(e),
    };
    let size = file.metadata()?.len();
    if size == 0 {
        return Ok(empty);
    }
    let mut input = BufReader::with_capacity(1 << 16, file);
    let (table, mut offset) = read_header(&mut input)?;
    let foreign = table != *codec::table();
    let header_len = offset;
    let mut rows = DiskRows::new();
    let mut plain = Vec::new();

    while size - offset >= HEAD as u64 {
        let mut head = [0; HEAD];
        input.read_exact(&mut head)?;
        let len = u32::from_le_bytes(le(&head[52..56])) as usize;
        if len > MAX_VALUE || len as u64 > size - offset - HEAD as u64 {
            break;
        }
        let mut data = vec![0; len];
        input.read_exact(&mut data)?;
        let mut hash = Xxh3::new();
        hash.update(&head[8..]);
        hash.update(&data);
        if hash.digest().to_le_bytes() != head[..8] {
            break;
        }
        offset += (HEAD + len) as u64;

        let key: [u8; 32] = le(&head[8..40]);
        let expires = i64::from_le_bytes(le(&head[40..48]));
        let raw = u32::from_le_bytes(le(&head[48..52]));
        // Tombstones and expired records also hide older values.
        if head[56] == TOMBSTONE || expires <= now {
            rows.remove(&key);
            continue;
        }
        let Some(mut codec) = Compression::from_byte(head[56]) else {
            return Err(invalid("unknown codec"));
        };
        let mut data = data.into_boxed_slice();
        if raw as usize > MAX_VALUE || data.len() > raw as usize {
            return Err(invalid("impossible record size"));
        }
        if foreign && codec == Compression::Small {
            codec::decode_into(&table, codec, &data, raw as usize, &mut plain)?;
            (codec, data) = codec::encode(&plain)?;
        }
        rows.insert(
            key,
            Arc::new(Entry {
                data,
                raw,
                codec,
                expires,
            }),
        );
    }

    let live: u64 = rows.values().map(|e| (HEAD + e.data.len()) as u64).sum();
    let rewrite = foreign || offset != size || size - header_len > 2 * live;
    Ok(Loaded { rows, rewrite })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_from_an_older_fsst_table_are_re_encoded() {
        let path = std::env::temp_dir().join(format!("tv-table-{}", std::process::id()));
        // A one-symbol table: code 0 decodes to "ab".
        let mut file = MAGIC.to_vec();
        file.push(1);
        file.extend_from_slice(b"ab\0\0\0\0\0\0\x02");
        let sum = xxh3_64(&file);
        file.extend_from_slice(&sum.to_le_bytes());
        let codes = [0u8; 10];
        let head = record_head(&[7; 32], i64::MAX, 20, Compression::Small as u8, &codes);
        file.extend_from_slice(&head);
        file.extend_from_slice(&codes);
        fs::write(&path, file).unwrap();

        let loaded = load(&path, 0).unwrap();
        fs::remove_file(&path).unwrap();
        let e = &loaded.rows[&[7; 32]];
        let mut out = Vec::new();
        codec::decode_into(codec::table(), e.codec, &e.data, e.raw as usize, &mut out).unwrap();

        assert!(loaded.rewrite);
        assert_eq!(out, b"ab".repeat(10));
    }
}
