//! Compression selection, the FSST symbol table and reusable zstd contexts.

use std::{cell::RefCell, io, sync::LazyLock};

/// Largest accepted value.
pub(crate) const MAX_VALUE: usize = 256 * 1024 * 1024;
/// Values shorter than this are never compressed.
const MIN_COMPRESS: usize = 16;
/// Largest value handled by FSST.
const MAX_SMALL: usize = 512;
/// Above this size, a weak FSST result is also tried with zstd.
const MIN_LARGE: usize = 64;
/// Scratch buffers larger than this are released after use.
const MAX_SCRATCH: usize = 1 << 20;

/// How a value is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Compression {
    /// Stored as is.
    Uncompressed = 0,
    /// FSST, for short text.
    Small = 1,
    /// Zstandard level 1.
    Large = 2,
}

impl Compression {
    pub(crate) fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Uncompressed),
            1 => Some(Self::Small),
            2 => Some(Self::Large),
            _ => None,
        }
    }
}

/// An FSST symbol table in the form needed for decoding and persisting.
#[derive(PartialEq, Eq)]
pub(crate) struct Table {
    pub(crate) symbols: Vec<[u8; 8]>,
    pub(crate) lengths: Vec<u8>,
}

struct Fsst {
    compressor: fsst::Compressor,
    table: Table,
}

static FSST: LazyLock<Fsst> = LazyLock::new(|| {
    let lines = include_bytes!("a_train_file.txt")
        .split(|&b| b == b'\n')
        .collect::<Vec<_>>();
    let compressor = fsst::Compressor::train(&lines);
    let table = Table {
        symbols: compressor
            .symbol_table()
            .iter()
            .map(|s| s.to_u64().to_le_bytes())
            .collect(),
        lengths: compressor.symbol_lengths().to_vec(),
    };
    Fsst { compressor, table }
});

/// The table used for all new FSST values.
pub(crate) fn table() -> &'static Table {
    &FSST.table
}

#[derive(Default)]
struct Contexts {
    compressor: Option<zstd::bulk::Compressor<'static>>,
    decompressor: Option<zstd::bulk::Decompressor<'static>>,
    scratch: Vec<u8>,
}

thread_local! {
    static CONTEXTS: RefCell<Contexts> = RefCell::default();
}

fn zstd_compress(data: &[u8], limit: usize) -> io::Result<Option<Box<[u8]>>> {
    CONTEXTS.with_borrow_mut(|ctx| {
        let compressor = match &mut ctx.compressor {
            Some(c) => c,
            slot => slot.insert(zstd::bulk::Compressor::new(1)?),
        };
        ctx.scratch.clear();
        ctx.scratch
            .reserve(zstd::zstd_safe::compress_bound(data.len()));
        compressor.compress_to_buffer(data, &mut ctx.scratch)?;
        let out = (ctx.scratch.len() < limit).then(|| Box::from(ctx.scratch.as_slice()));
        if ctx.scratch.capacity() > MAX_SCRATCH {
            ctx.scratch = Vec::new();
        }
        Ok(out)
    })
}

/// Picks the smallest worthwhile representation of `data`.
pub(crate) fn encode(data: &[u8]) -> io::Result<(Compression, Box<[u8]>)> {
    if data.len() > MAX_VALUE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "value exceeds 256 MiB",
        ));
    }
    let raw = || (Compression::Uncompressed, Box::from(data));
    if data.len() < MIN_COMPRESS {
        return Ok(raw());
    }
    // Compression must save more than 1/16, otherwise decoding is not worth it.
    let mut limit = data.len() - data.len() / 16;
    let mut best = None;
    if data.len() <= MAX_SMALL {
        let small = FSST.compressor.compress(data);
        if small.len() < limit {
            limit = small.len();
            best = Some((Compression::Small, small.into_boxed_slice()));
        }
    }
    let weak = best.is_none() || limit * 2 > data.len();
    if (data.len() > MAX_SMALL || (data.len() >= MIN_LARGE && weak))
        && let Some(large) = zstd_compress(data, limit)?
    {
        best = Some((Compression::Large, large));
    }
    Ok(best.unwrap_or_else(raw))
}

fn corrupt() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "corrupt compressed value")
}

/// Safe FSST decoder. Never panics and never allocates beyond `out`.
fn fsst_decode(table: &Table, data: &[u8], raw: usize, out: &mut Vec<u8>) -> io::Result<()> {
    // Room for one full 8-byte store past the largest value.
    let mut buf = [0u8; MAX_SMALL + 8];
    let mut len = 0;
    let mut codes = data.iter();
    while let Some(&code) = codes.next() {
        if len > MAX_SMALL {
            return Err(corrupt());
        }
        if code == 255 {
            buf[len] = *codes.next().ok_or_else(corrupt)?;
            len += 1;
        } else {
            let symbol = table.symbols.get(usize::from(code)).ok_or_else(corrupt)?;
            buf[len..len + 8].copy_from_slice(symbol);
            len += usize::from(table.lengths[usize::from(code)]);
        }
    }
    if len != raw || raw > MAX_SMALL {
        return Err(corrupt());
    }
    out.extend_from_slice(&buf[..len]);
    Ok(())
}

/// Replaces the contents of `out` with the decoded value.
pub(crate) fn decode_into(
    table: &Table,
    codec: Compression,
    data: &[u8],
    raw: usize,
    out: &mut Vec<u8>,
) -> io::Result<()> {
    out.clear();
    out.reserve(raw);
    match codec {
        Compression::Uncompressed => out.extend_from_slice(data),
        Compression::Small => fsst_decode(table, data, raw, out)?,
        Compression::Large => CONTEXTS.with_borrow_mut(|ctx| {
            let decompressor = match &mut ctx.decompressor {
                Some(d) => d,
                slot => slot.insert(zstd::bulk::Decompressor::new()?),
            };
            decompressor.decompress_to_buffer(data, out).map(drop)
        })?,
    }
    if out.len() == raw {
        Ok(())
    } else {
        Err(corrupt())
    }
}
