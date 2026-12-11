use std::{collections::HashMap, net::SocketAddr, sync::Arc};

use bencode::from_bytes;
use buffers::{ByteBuf, ByteBufOwned};
use bytes::Bytes;
use librqbit_core::{
    constants::CHUNK_SIZE,
    hash_id::{Id20, Id32},
    lengths::{ChunkInfo, last_element_size},
    merkle,
    torrent_metainfo::TorrentMetaV1Info,
};
use parking_lot::{Mutex, RwLock};
use peer_binary_protocol::{
    HashRequest, Handshake, Message,
    extended::{
        ExtendedMessage,
        handshake::ExtendedHandshake,
        ut_metadata::{UtMetadata, UtMetadataData},
    },
};
use sha1w::{ISha1, Sha1};
use tokio::sync::mpsc::UnboundedSender;
use tracing::trace;

use crate::{
    peer_connection::{
        PeerConnection, PeerConnectionHandler, PeerConnectionOptions, WriterRequest,
    },
    spawn_utils::BlockingSpawner,
    stream_connect::{ConnectionKind, StreamConnector},
};

/// BEP 52: a file whose piece layer we still need, and how to ask for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerNeed {
    pub root: [u8; 32],
    pub num_pieces: u32,
    pub piece_length: u32,
}

impl LayerNeed {
    /// The piece layer filled up to a power of two.
    fn width(&self) -> u32 {
        self.num_pieces.max(1).next_power_of_two()
    }

    /// The hash requests that fetch the whole layer: one when it fits in 512 hashes, else
    /// chunks of 512 with proofs up to the root.
    fn requests(&self) -> Vec<HashRequest> {
        let width = self.width();
        let count = width.min(512);
        let proof_layers = width.trailing_zeros().saturating_sub(1);
        (0..width / count)
            .map(|i| HashRequest {
                pieces_root: Id32::new(self.root),
                base_layer: merkle::piece_layer_level(self.piece_length),
                index: i * count,
                length: count,
                proof_layers,
            })
            .collect()
    }
}

/// The files of a pure v2 info dict that have no piece layer yet.
pub(crate) fn layer_needs(info: &TorrentMetaV1Info<ByteBufOwned>) -> Vec<LayerNeed> {
    if !info.is_v2() || info.has_v1_pieces() {
        return Vec::new();
    }
    let Ok(v) = info.clone().validate() else {
        return Vec::new();
    };
    let Some(v2) = v.v2() else {
        return Vec::new();
    };
    let mut needs: Vec<LayerNeed> = v2
        .missing_layers()
        .map(|f| LayerNeed {
            root: f.root,
            num_pieces: f.num_pieces,
            piece_length: v2.piece_length,
        })
        .collect();
    needs.sort_by_key(|n| n.root);
    needs.dedup_by_key(|n| n.root);
    needs
}

/// What a peer gave us: the info dict and, for a v2 torrent, the piece layers it lacked.
#[derive(Debug, Clone)]
pub struct FetchedMetainfo {
    pub info: TorrentMetaV1Info<ByteBufOwned>,
    pub info_bytes: ByteBufOwned,
    pub piece_layers: Vec<([u8; 32], Vec<[u8; 32]>)>,
}

/// Fetches the info dict from one peer (ut_metadata), then the missing BEP 52 piece layers.
/// With `known` the info dict is already there and only the layers are fetched.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn read_metainfo_from_peer(
    addr: SocketAddr,
    peer_id: Id20,
    info_hash: Id20,
    known: Option<(TorrentMetaV1Info<ByteBufOwned>, ByteBufOwned)>,
    peer_connection_options: Option<PeerConnectionOptions>,
    spawner: BlockingSpawner,
    connector: Arc<StreamConnector>,
    client_name_and_version: String,
) -> anyhow::Result<TorrentAndInfoBytes> {
    let (result_tx, result_rx) =
        tokio::sync::oneshot::channel::<Result<TorrentAndInfoBytes, bencode::DeserializeError>>();
    let (writer_tx, writer_rx) = tokio::sync::mpsc::unbounded_channel::<WriterRequest>();
    let handler = Handler {
        addr,
        info_hash,
        writer_tx,
        result_tx: Mutex::new(Some(result_tx)),
        locked: RwLock::new(None),
        layers: Mutex::new(known.map(|(info, info_bytes)| {
            let needs = layer_needs(&info);
            LayerFetch::new(info, info_bytes, needs)
        })),
        client_name_and_version,
    };
    let connection = PeerConnection::new(
        addr,
        info_hash,
        peer_id,
        handler,
        peer_connection_options,
        spawner,
        connector,
    );

    let result_reader = result_rx;
    let (_, brx) = tokio::sync::broadcast::channel(1);
    let connection_runner = async move { connection.manage_peer_outgoing(writer_rx, brx).await };

    tokio::select! {
        result = result_reader => Ok(result??),
        whatever = connection_runner => match whatever {
            Ok(_) => anyhow::bail!("connection runner completed first"),
            Err(e) => Err(e.into())
        }
    }
}

#[derive(Default)]
struct HandlerLocked {
    metadata_size: u32,
    total_pieces: usize,
    buffer: Vec<u8>,
    received_pieces: Vec<bool>,
}

impl HandlerLocked {
    fn new(metadata_size: u32) -> anyhow::Result<Self> {
        if metadata_size > 32 * 1024 * 1024 {
            anyhow::bail!("metadata size {} is too big", metadata_size);
        }
        let buffer = vec![0u8; metadata_size as usize];
        let total_pieces: usize = (metadata_size as u64)
            .div_ceil(CHUNK_SIZE as u64)
            .try_into()?;
        let received_pieces = vec![false; total_pieces];
        Ok(Self {
            metadata_size,
            received_pieces,
            buffer,
            total_pieces,
        })
    }
    fn piece_size(&self, index: u32) -> usize {
        if index as usize == self.total_pieces - 1 {
            last_element_size(self.metadata_size as u64, CHUNK_SIZE as u64)
                .try_into()
                .unwrap()
        } else {
            CHUNK_SIZE as usize
        }
    }
    fn record_piece(
        &mut self,
        d: &UtMetadataData<ByteBuf>,
        info_hash: &Id20,
    ) -> anyhow::Result<bool> {
        let piece = d.piece();
        if piece as usize >= self.total_pieces {
            anyhow::bail!("wrong index");
        }
        let offset = (piece * CHUNK_SIZE) as usize;
        let size = self.piece_size(piece);
        if d.len() != size {
            anyhow::bail!(
                "expected length of piece {} to be {}, but got {}",
                piece,
                size,
                d.len()
            );
        }
        if self.received_pieces[piece as usize] {
            anyhow::bail!("already received piece {}", piece);
        }
        d.copy_to_slice(&mut self.buffer[offset..offset + d.len()]);
        self.received_pieces[piece as usize] = true;

        if self.received_pieces.iter().all(|p| *p) {
            // check metadata: SHA-1 (v1, hybrid), or SHA-256 truncated to 20 bytes (BEP 52,
            // a torrent known only by its v2 hash).
            let mut hash = Sha1::new();
            hash.update(&self.buffer);
            if hash.finish() != info_hash.0
                && merkle::sha256(&self.buffer)[..20] != info_hash.0[..]
            {
                anyhow::bail!("info checksum invalid");
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

pub type TorrentAndInfoBytes = FetchedMetainfo;

/// BEP 52 piece layers being fetched from this peer.
struct LayerFetch {
    info: TorrentMetaV1Info<ByteBufOwned>,
    info_bytes: ByteBufOwned,
    needs: HashMap<[u8; 32], LayerNeed>,
    /// root -> layer hashes (filled up to the layer width) as they come.
    got: HashMap<[u8; 32], Vec<Option<[u8; 32]>>>,
    outstanding: usize,
    sent: bool,
}

impl LayerFetch {
    fn new(
        info: TorrentMetaV1Info<ByteBufOwned>,
        info_bytes: ByteBufOwned,
        needs: Vec<LayerNeed>,
    ) -> Self {
        Self {
            info,
            info_bytes,
            got: needs
                .iter()
                .map(|n| (n.root, vec![None; n.width() as usize]))
                .collect(),
            needs: needs.into_iter().map(|n| (n.root, n)).collect(),
            outstanding: 0,
            sent: false,
        }
    }

    fn requests(&mut self) -> Vec<HashRequest> {
        if self.sent {
            return Vec::new();
        }
        self.sent = true;
        let mut out: Vec<HashRequest> = self.needs.values().flat_map(|n| n.requests()).collect();
        out.sort_by_key(|r| (r.pieces_root, r.index));
        self.outstanding = out.len();
        out
    }

    fn on_hashes(&mut self, req: &HashRequest, hashes: &[[u8; 32]]) -> anyhow::Result<()> {
        let root = req.pieces_root.0;
        let need = self
            .needs
            .get(&root)
            .ok_or_else(|| anyhow::anyhow!("hashes for a file we did not ask about"))?;
        let base = merkle::verify_hashes(
            &root,
            need.width() as usize,
            req.index,
            req.length,
            hashes,
        )
        .ok_or_else(|| anyhow::anyhow!("the peer's piece layer hashes do not prove out"))?;
        let slot = self.got.get_mut(&root).unwrap();
        for (i, h) in base.iter().enumerate() {
            if let Some(s) = slot.get_mut(req.index as usize + i) {
                *s = Some(*h);
            }
        }
        self.outstanding = self.outstanding.saturating_sub(1);
        Ok(())
    }

    fn done(&self) -> bool {
        self.sent && self.outstanding == 0
    }

    fn finish(self) -> anyhow::Result<FetchedMetainfo> {
        let mut piece_layers = Vec::new();
        for (root, need) in &self.needs {
            let got = &self.got[root];
            let layer = got[..need.num_pieces as usize]
                .iter()
                .map(|h| h.ok_or_else(|| anyhow::anyhow!("a piece layer is incomplete")))
                .collect::<anyhow::Result<Vec<_>>>()?;
            piece_layers.push((*root, layer));
        }
        piece_layers.sort_by_key(|(r, _)| *r);
        Ok(FetchedMetainfo {
            info: self.info,
            info_bytes: self.info_bytes,
            piece_layers,
        })
    }
}

struct Handler {
    addr: SocketAddr,
    info_hash: Id20,
    writer_tx: UnboundedSender<WriterRequest>,
    result_tx: Mutex<
        Option<
            tokio::sync::oneshot::Sender<Result<TorrentAndInfoBytes, bencode::DeserializeError>>,
        >,
    >,
    locked: RwLock<Option<HandlerLocked>>,
    layers: Mutex<Option<LayerFetch>>,
    client_name_and_version: String,
}

impl Handler {
    fn send_result(
        &self,
        r: Result<TorrentAndInfoBytes, bencode::DeserializeError>,
    ) -> anyhow::Result<()> {
        self.result_tx
            .lock()
            .take()
            .ok_or_else(|| anyhow::anyhow!("oneshot is consumed"))?
            .send(r)
            .map_err(|_| anyhow::anyhow!("torrent info deserialized, but consumer closed"))
    }

    /// Asks for the missing piece layers, or hands the result over when none are missing.
    fn start_layers(&self) -> anyhow::Result<()> {
        let mut g = self.layers.lock();
        let Some(fetch) = g.as_mut() else {
            return Ok(());
        };
        if fetch.needs.is_empty() {
            let fetch = g.take().unwrap();
            drop(g);
            return self.send_result(Ok(fetch.finish()?));
        }
        for r in fetch.requests() {
            self.writer_tx
                .send(WriterRequest::Message(Message::HashRequest(r)))?;
        }
        Ok(())
    }
}

impl PeerConnectionHandler for Handler {
    fn should_send_bitfield(&self) -> bool {
        false
    }

    fn serialize_bitfield_message_to_buf(&self, _buf: &mut [u8]) -> anyhow::Result<usize> {
        Ok(0)
    }

    fn on_handshake(
        &self,
        handshake: Handshake,
        _kind: ConnectionKind,
        _encrypted: bool,
    ) -> anyhow::Result<()> {
        if !handshake.supports_extended() {
            anyhow::bail!(
                "this peer does not support extended handshaking, which is a prerequisite to download metadata"
            )
        }
        Ok(())
    }

    async fn on_received_message(&self, msg: Message<'_>) -> anyhow::Result<()> {
        trace!("{}: received message: {:?}", self.addr, msg);

        match msg {
            Message::Extended(ExtendedMessage::UtMetadata(UtMetadata::Data(utdata))) => {
                let Some(piece_ready) = self
                    .locked
                    .write()
                    .as_mut()
                    .map(|l| l.record_piece(&utdata, &self.info_hash))
                    .transpose()?
                else {
                    return Ok(());
                };
                if piece_ready {
                    let buf = Bytes::from(self.locked.write().take().unwrap().buffer);
                    let info = from_bytes::<TorrentMetaV1Info<ByteBuf>>(&buf)
                        .map(|i| {
                            use clone_to_owned::CloneToOwned;
                            i.clone_to_owned(Some(&buf))
                        })
                        .map_err(|e| {
                            trace!("error deserializing TorrentMetaV1Info: {e:#}");
                            e.into_kind()
                        });
                    match info {
                        Ok(info) => {
                            let needs = layer_needs(&info);
                            *self.layers.lock() =
                                Some(LayerFetch::new(info, ByteBufOwned(buf), needs));
                            self.start_layers()?;
                        }
                        Err(e) => self.send_result(Err(e))?,
                    }
                }
            }
            Message::Hashes(h) => {
                let mut g = self.layers.lock();
                let fetch = g
                    .as_mut()
                    .ok_or_else(|| anyhow::anyhow!("hashes we did not ask for"))?;
                fetch.on_hashes(&h.request, &h.hashes)?;
                if fetch.done() {
                    let fetch = g.take().unwrap();
                    drop(g);
                    self.send_result(Ok(fetch.finish()?))?;
                }
            }
            Message::HashReject(r) => {
                anyhow::bail!("the peer refused to send piece layer hashes ({r:?})")
            }
            _ => {}
        }
        Ok(())
    }

    fn on_uploaded_bytes(&self, _bytes: u32) {}

    fn read_chunk(&self, _chunk: &ChunkInfo, _buf: &mut [u8]) -> anyhow::Result<()> {
        anyhow::bail!("the peer is not supposed to be requesting chunks")
    }

    fn on_extended_handshake(
        &self,
        extended_handshake: &ExtendedHandshake<ByteBuf>,
    ) -> anyhow::Result<()> {
        self.writer_tx
            .send(WriterRequest::Message(Message::Unchoke))?;
        self.writer_tx
            .send(WriterRequest::Message(Message::Interested))?;

        // The info dict is known: only piece layers are wanted.
        if self.layers.lock().is_some() {
            return self.start_layers();
        }

        let metadata_size = match extended_handshake.metadata_size {
            Some(metadata_size) => metadata_size,
            None => anyhow::bail!("peer does not have metadata_size"),
        };

        if extended_handshake.m.ut_metadata.is_none() {
            anyhow::bail!("peer does not support ut_metadata");
        }

        let inner = HandlerLocked::new(metadata_size)?;
        let total_pieces = inner.total_pieces;

        self.locked.write().replace(inner);

        for i in 0..total_pieces {
            self.writer_tx
                .send(WriterRequest::Message(Message::Extended(
                    ExtendedMessage::UtMetadata(UtMetadata::Request(i.try_into()?)),
                )))?;
        }
        Ok(())
    }

    fn should_transmit_have(&self, _id: librqbit_core::lengths::ValidPieceIndex) -> bool {
        false
    }

    fn client_name_and_version(&self) -> &str {
        &self.client_name_and_version
    }
}

#[cfg(test)]
mod tests {
    use super::LayerNeed;

    #[test]
    fn layer_requests_cover_the_layer() {
        let small = LayerNeed {
            root: [1; 32],
            num_pieces: 3,
            piece_length: 65536,
        };
        let r = small.requests();
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].base_layer, r[0].index, r[0].length, r[0].proof_layers), (2, 0, 4, 1));

        let big = LayerNeed {
            root: [2; 32],
            num_pieces: 1001,
            piece_length: 1 << 20,
        };
        let r = big.requests();
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].index, 512);
        assert!(r.iter().all(|r| r.length == 512 && r.proof_layers == 9 && r.base_layer == 6));
    }
}
