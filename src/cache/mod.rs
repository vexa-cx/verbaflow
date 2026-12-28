mod codec;
mod store;

pub use codec::Compression;

use elsa::sync::FrozenVec;
use std::{
    collections::{HashMap, hash_map::RandomState},
    fmt,
    fs::File,
    hash::{BuildHasher, BuildHasherDefault, Hash, Hasher},
    io,
    ops::Deref,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const SHARDS: usize = 64;
const NEVER: i64 = i64::MAX;

/// An immutable stored value.
struct Entry {
    data: Box<[u8]>,
    raw: u32,
    codec: Compression,
    /// Unix milliseconds.
    expires: i64,
}

impl Entry {
    fn live(&self, now: i64) -> bool {
        self.expires > now
    }

    fn decode_into(&self, out: &mut Vec<u8>) -> io::Result<()> {
        codec::decode_into(
            codec::table(),
            self.codec,
            &self.data,
            self.raw as usize,
            out,
        )
    }

    fn decode(&self) -> io::Result<Box<[u8]>> {
        let mut out = Vec::new();
        self.decode_into(&mut out)?;
        Ok(out.into_boxed_slice())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    Temp(u128),
    Disk([u8; 32]),
}

impl Key {
    /// The key is already a strong hash, so 64 of its bits are enough.
    fn short(&self) -> u64 {
        match self {
            Self::Temp(h) => *h as u64,
            Self::Disk(h) => u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]),
        }
    }
}

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.short());
    }
}

#[derive(Default)]
struct Prehashed(u64);

impl Hasher for Prehashed {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("Key only writes a u64")
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

struct Slot {
    entry: Arc<Entry>,
    /// Index into the shard's pins once a reference has been lent out.
    pin: OnceLock<usize>,
    /// Kept in memory mode only: detects collisions and allows re-hashing.
    original: Option<Box<[u8]>>,
}

impl Slot {
    fn new(entry: Arc<Entry>, original: Option<Box<[u8]>>) -> Self {
        Self {
            entry,
            original,
            pin: OnceLock::new(),
        }
    }
}

struct Pinned {
    entry: Arc<Entry>,
    decoded: OnceLock<Box<[u8]>>,
}

type Map = HashMap<Key, Slot, BuildHasherDefault<Prehashed>>;

#[derive(Default)]
struct Shard {
    map: RwLock<Map>,
    /// Append-only while shared, which is what makes lent references sound.
    pins: FrozenVec<Box<Pinned>>,
}

impl Shard {
    // No user code runs under these locks and every update is a single
    // insert or remove, so a poisoned lock still guards consistent data.
    fn read(&self) -> RwLockReadGuard<'_, Map> {
        self.map.read().unwrap_or_else(PoisonError::into_inner)
    }
    fn write(&self) -> RwLockWriteGuard<'_, Map> {
        self.map.write().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Disk {
    log: Mutex<store::Log>,
    path: PathBuf,
    _lock: File,
}

impl Disk {
    fn log(&self) -> MutexGuard<'_, store::Log> {
        self.log.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Point-in-time statistics over live entries.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheStats {
    /// Number of live entries.
    pub entries: usize,
    /// Stored payload bytes, including values kept raw.
    pub compressed_size: u64,
    /// Original value bytes.
    pub uncompressed_size: u64,
    /// Entries stored as is.
    pub raw_entries: usize,
    /// Entries stored with FSST.
    pub fsst_entries: usize,
    /// Entries stored with zstd.
    pub zstd_entries: usize,
    /// Whether a file backs the cache.
    pub persistent: bool,
}

/// An owned value returned by [`Cache::get`]. Derefs to `[u8]`.
pub struct Value(Repr);

enum Repr {
    Shared(Arc<Entry>),
    Owned(Box<[u8]>),
}

impl Deref for Value {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match &self.0 {
            Repr::Shared(entry) => &entry.data,
            Repr::Owned(bytes) => bytes,
        }
    }
}

impl AsRef<[u8]> for Value {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

/// A thread-safe compressed byte cache, optionally backed by a file.
pub struct Cache {
    shards: Box<[Shard]>,
    disk: Option<Disk>,
    ttl: Option<Duration>,
    seed: u64,
}

impl Default for Cache {
    fn default() -> Self {
        Self::new()
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(NEVER - 1))
}

fn deadline(ttl: Option<Duration>) -> io::Result<i64> {
    let Some(ttl) = ttl else { return Ok(NEVER) };
    i64::try_from(ttl.as_nanos().div_ceil(1_000_000))
        .ok()
        .and_then(|ms| now().checked_add(ms))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "TTL too large"))
}

fn new_shards() -> Box<[Shard]> {
    (0..SHARDS).map(|_| Shard::default()).collect()
}

fn shard_index(key: &Key) -> usize {
    // Middle bits: the hash map itself uses the lowest and highest ones.
    (key.short() >> 32) as usize % SHARDS
}

impl Cache {
    /// Creates an in-memory cache with no expiration.
    pub fn new() -> Self {
        Self {
            shards: new_shards(),
            disk: None,
            ttl: None,
            // Random per cache, so memory keys cannot be crafted to cluster.
            seed: RandomState::new().hash_one(0u8),
        }
    }

    /// Sets the default TTL for later insertions. `None` disables it.
    pub fn set_ttl(&mut self, ttl: Option<Duration>) {
        self.ttl = ttl;
    }

    fn key(&self, key: &[u8]) -> Key {
        if self.disk.is_some() {
            Key::Disk(*blake3::hash(key).as_bytes())
        } else {
            Key::Temp(xxhash_rust::xxh3::xxh3_128_with_seed(key, self.seed))
        }
    }

    fn shard(&self, key: &Key) -> &Shard {
        &self.shards[shard_index(key)]
    }

    /// Inserts or replaces a value using the default TTL.
    ///
    /// # Errors
    /// Fails for values over 256 MiB, on write errors, or on a hash collision.
    pub fn add(&self, key: impl AsRef<[u8]>, data: impl AsRef<[u8]>) -> io::Result<()> {
        self.add_with_ttl(key, data, self.ttl)
    }

    /// Inserts with an explicit TTL. `None` means the entry never expires.
    ///
    /// # Errors
    /// See [`Cache::add`]. Also fails if the TTL overflows the clock.
    pub fn add_with_ttl(
        &self,
        key: impl AsRef<[u8]>,
        data: impl AsRef<[u8]>,
        ttl: Option<Duration>,
    ) -> io::Result<()> {
        let (original, data) = (key.as_ref(), data.as_ref());
        // Hash and compress before taking any lock.
        let id = self.key(original);
        let (codec, stored) = codec::encode(data)?;
        let entry = Arc::new(Entry {
            data: stored,
            raw: data.len() as u32,
            codec,
            expires: deadline(ttl)?,
        });

        let mut map = self.shard(&id).write();
        let original = match (&id, &self.disk) {
            (Key::Disk(hash), Some(disk)) => {
                disk.log().put(hash, &entry)?;
                None
            }
            _ => {
                let clash = map.get(&id).is_some_and(|slot| {
                    slot.original.as_deref() != Some(original) && slot.entry.live(now())
                });
                if clash {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "XXH3 collision",
                    ));
                }
                Some(Box::from(original))
            }
        };
        map.insert(id, Slot::new(entry, original));
        Ok(())
    }

    /// Runs `f` on the live slot for `key`, holding only a shard read lock.
    fn lookup<'a, T>(&'a self, key: &[u8], f: impl FnOnce(&'a Shard, &Slot) -> T) -> Option<T> {
        let id = self.key(key);
        let shard = self.shard(&id);
        let map = shard.read();
        let slot = map.get(&id)?;
        let matches = slot.original.as_deref().is_none_or(|o| o == key);
        let fresh = slot.entry.expires == NEVER || slot.entry.live(now());
        (matches && fresh).then(|| f(shard, slot))
    }

    /// Borrows a value. The bytes stay valid across replacement, removal and
    /// expiry, until the next `&mut self` call. See the crate docs for the
    /// memory cost, and prefer [`Cache::get`] for churning workloads.
    pub fn find(&self, key: impl AsRef<[u8]>) -> Option<&[u8]> {
        let (shard, index) = self.lookup(key.as_ref(), |shard, slot| {
            let index = *slot.pin.get_or_init(|| {
                shard.pins.push_get_index(Box::new(Pinned {
                    entry: Arc::clone(&slot.entry),
                    decoded: OnceLock::new(),
                }))
            });
            (shard, index)
        })?;
        // Decode after the lock is released.
        let pinned = shard.pins.get(index)?;
        if pinned.entry.codec == Compression::Uncompressed {
            return Some(&pinned.entry.data);
        }
        if let Some(bytes) = pinned.decoded.get() {
            return Some(bytes);
        }
        let bytes = pinned.entry.decode().ok()?;
        Some(pinned.decoded.get_or_init(|| bytes))
    }

    /// Returns an owned value that pins nothing. Uncompressed values are
    /// shared without copying.
    pub fn get(&self, key: impl AsRef<[u8]>) -> Option<Value> {
        let entry = self.lookup(key.as_ref(), |_, slot| Arc::clone(&slot.entry))?;
        Some(Value(match entry.codec {
            Compression::Uncompressed => Repr::Shared(entry),
            _ => Repr::Owned(entry.decode().ok()?),
        }))
    }

    /// Decodes into a caller-owned buffer, so a warm buffer means no
    /// allocation. Returns `false` and leaves `out` empty on a miss.
    ///
    /// # Errors
    /// Fails if the stored payload cannot be decoded.
    pub fn read_into(&self, key: impl AsRef<[u8]>, out: &mut Vec<u8>) -> io::Result<bool> {
        out.clear();
        let Some(entry) = self.lookup(key.as_ref(), |_, slot| Arc::clone(&slot.entry)) else {
            return Ok(false);
        };
        entry.decode_into(out)?;
        Ok(true)
    }

    /// Removes a key. Returns whether a live entry existed.
    ///
    /// # Errors
    /// Fails if the removal cannot be written to the file.
    pub fn remove(&self, key: impl AsRef<[u8]>) -> io::Result<bool> {
        let original = key.as_ref();
        let id = self.key(original);
        let mut map = self.shard(&id).write();
        let Some(slot) = map.get(&id) else {
            return Ok(false);
        };
        if slot.original.as_deref().is_some_and(|o| o != original) {
            return Ok(false);
        }
        let live = slot.entry.live(now());
        if let (Key::Disk(hash), Some(disk)) = (&id, &self.disk) {
            disk.log().delete(hash)?;
        }
        map.remove(&id);
        Ok(live)
    }

    /// Drops expired entries without exclusive access and returns how many.
    /// The file shrinks on the next [`Cache::compact`].
    pub fn purge_expired(&self) -> usize {
        let t = now();
        let mut removed = 0;
        for shard in &self.shards {
            let mut map = shard.write();
            let before = map.len();
            map.retain(|_, slot| slot.entry.live(t));
            removed += before - map.len();
        }
        removed
    }

    /// Statistics over live entries. Visits every entry.
    pub fn stats(&self) -> CacheStats {
        let t = now();
        let mut stats = CacheStats {
            persistent: self.disk.is_some(),
            ..Default::default()
        };
        for shard in &self.shards {
            for slot in shard.read().values().filter(|s| s.entry.live(t)) {
                let e = &slot.entry;
                stats.entries += 1;
                stats.compressed_size += e.data.len() as u64;
                stats.uncompressed_size += u64::from(e.raw);
                match e.codec {
                    Compression::Uncompressed => stats.raw_entries += 1,
                    Compression::Small => stats.fsst_entries += 1,
                    Compression::Large => stats.zstd_entries += 1,
                }
            }
        }
        stats
    }

    /// Forces written data to stable storage. A no-op in memory mode.
    ///
    /// # Errors
    /// Returns the underlying `fsync` error.
    pub fn sync(&self) -> io::Result<()> {
        self.disk.as_ref().map_or(Ok(()), |disk| disk.log().sync())
    }

    /// Frees expired entries and every lent buffer, then rewrites the file
    /// without dead records.
    ///
    /// # Errors
    /// On failure the previous file stays in place.
    pub fn compact(&mut self) -> io::Result<()> {
        let t = now();
        for shard in &mut self.shards {
            let map = shard.map.get_mut().unwrap_or_else(PoisonError::into_inner);
            map.retain(|_, slot| {
                slot.pin.take();
                slot.entry.live(t)
            });
            map.shrink_to_fit();
            shard.pins = FrozenVec::new();
        }
        let Some(disk) = &mut self.disk else {
            return Ok(());
        };
        let maps: Vec<_> = self.shards.iter().map(Shard::read).collect();
        let rows = maps
            .iter()
            .flat_map(|m| m.iter())
            .filter_map(|(key, slot)| match key {
                Key::Disk(hash) => Some((hash, &*slot.entry)),
                Key::Temp(_) => None,
            });
        let log = store::write_snapshot(&disk.path, rows)?;
        *disk.log.get_mut().unwrap_or_else(PoisonError::into_inner) = log;
        Ok(())
    }

    /// Opens or creates the file at `db_path` and moves the cache onto it.
    /// Live entries in memory win over entries with the same key in the file.
    ///
    /// # Errors
    /// Fails if already persistent, if another cache holds the file, if the
    /// file is not a cache file, or on I/O errors. The cache is then unchanged.
    pub fn set_persistent(&mut self, db_path: impl AsRef<Path>) -> io::Result<()> {
        if self.disk.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "already persistent",
            ));
        }
        let path = db_path.as_ref();
        if path.file_name().is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a file path",
            ));
        }
        // Absolute, so a later change of directory cannot redirect compaction.
        let path = std::path::absolute(path)?;
        let lock = store::lock(&path)?;
        let t = now();
        let store::Loaded {
            mut rows,
            mut rewrite,
        } = store::load(&path, t)?;

        for shard in &self.shards {
            for slot in shard.read().values() {
                let Some(original) = &slot.original else {
                    continue;
                };
                let hash = *blake3::hash(original).as_bytes();
                if slot.entry.live(t) {
                    rows.insert(hash, Arc::clone(&slot.entry));
                    rewrite = true;
                } else {
                    // An expired newer value must not revive an older one.
                    rewrite |= rows.remove(&hash).is_some();
                }
            }
        }

        let log = if rewrite {
            store::write_snapshot(&path, rows.iter().map(|(k, e)| (k, &**e)))?
        } else {
            store::Log::open(&path)?
        };

        // Nothing below can fail.
        let mut shards = new_shards();
        for (hash, entry) in rows {
            let key = Key::Disk(hash);
            let map = shards[shard_index(&key)].map.get_mut();
            map.unwrap_or_else(PoisonError::into_inner)
                .insert(key, Slot::new(entry, None));
        }
        self.shards = shards;
        self.disk = Some(Disk {
            log: Mutex::new(log),
            path,
            _lock: lock,
        });
        Ok(())
    }
}

impl Drop for Cache {
    fn drop(&mut self) {
        // Best effort. Call `sync` to observe errors.
        let _ = self.sync();
    }
}
