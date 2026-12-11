//! BEP 52: answering peers' `hash request` messages from the piece layers we have.

use librqbit_core::merkle::PieceTree;
use peer_binary_protocol::{HashRequest, Hashes, Message};
use tracing::trace;

use crate::peer_connection::WriterRequest;

use super::PeerHandler;

impl PeerHandler {
    /// Answers with the requested hashes and their proof, or with `hash reject` when we
    /// can't (a v1 torrent, an unknown file, a layer below the piece layer, a bad request).
    pub(super) fn on_hash_request(&self, req: HashRequest) -> anyhow::Result<()> {
        let hashes = self.state.metadata.info.v2().and_then(|v2| {
            let f = v2.files.iter().find(|f| f.root == req.pieces_root.0)?;
            let layer = f.layer.as_ref()?;
            PieceTree::new(layer, v2.piece_length).get_hashes(
                req.base_layer,
                req.index,
                req.length,
                req.proof_layers,
            )
        });
        trace!(?req, served = hashes.is_some(), "hash request");
        let msg = match hashes {
            Some(hashes) => Message::Hashes(Hashes {
                request: req,
                hashes,
            }),
            None => Message::HashReject(req),
        };
        self.tx.send(WriterRequest::Message(msg))?;
        Ok(())
    }
}
