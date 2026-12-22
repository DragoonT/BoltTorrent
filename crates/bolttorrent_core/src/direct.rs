//! Direct downloads (issue #46): an http(s) link to a file, not to a .torrent. Each is a row of
//! the list beside the torrents ([`TorrentRow::direct`](crate::TorrentRow)) with an id that looks
//! like an info hash, so every command that takes one finds it.

/// What the list says of a direct download beside what every row says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectRow {
    /// Only the host: an address may carry a personal key. The whole link is
    /// `Engine::magnet_link`'s answer.
    pub host: String,
    /// The server said how large the file is. Until then `total_bytes` is 0 and there is no
    /// percent and no time left to tell.
    pub size_known: bool,
    /// The server sends the rest of a file: a pause keeps what is here. Otherwise going on
    /// starts it over.
    pub resumes: bool,
    /// It failed and is asked again by itself.
    pub retry: Option<DirectRetry>,
}

/// A direct download between two tries; its state is still "downloading".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectRetry {
    pub in_secs: u64,
    /// Failed tries in a row so far.
    pub tries: u32,
    /// Why the last one failed.
    pub why: String,
}

/// What a link gives, as the add dialog shows it before anything is downloaded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectLook {
    pub host: String,
    pub size_known: bool,
    pub resumes: bool,
}
