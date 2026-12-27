//! What BoltTorrent calls itself to trackers, peers and the sites it asks (issue #114), all of it from
//! here: the name in the User-Agent and in the extension handshake (BEP 10), and the peer id (BEP 20).
//! They change together: a tracker that checks both takes no client that says two things.

use librqbit::{Id20, SessionOptions, crate_version, generate_azereus_style};

/// "BoltTorrent/2.9.1". The version is this crate's, which `tools\release.ps1` keeps the same as the
/// program's (a test of `bolttorrent-services` looks).
pub const NAME: &str = concat!("BoltTorrent/", env!("CARGO_PKG_VERSION"));

/// What HTTP trackers are told in anonymous mode: what libtorrent tells them then, whatever client it is in.
pub(crate) const NOBODY: &str = "curl/7.81.0";

/// The two letters of the peer id, `-Bo2910-`. Nobody has them: not BEP 20 and not the lists of libtorrent,
/// Transmission, BiglyBT, WebTorrent, rTorrent and Wireshark. `BT`, `Bt` and `BL` are taken, and `BO` begins as
/// the `-BOW` of Bits on Wheels does.
const LETTERS: [u8; 2] = *b"Bo";

/// Gives a session its name, unless it has one already: anonymous mode has chosen to say nothing of itself. `prefix` is
/// `peer_id_prefix` of config.toml: it takes the place of the first eight characters of the peer id only.
pub(crate) fn introduce(opts: &mut SessionOptions, prefix: Option<&str>) {
    opts.client_name_and_version.get_or_insert_with(|| NAME.to_owned());
    opts.peer_id.get_or_insert_with(|| peer_id(prefix));
}

fn peer_id(prefix: Option<&str>) -> Id20 {
    let Some(prefix) = prefix else {
        return generate_azereus_style(LETTERS, crate_version!());
    };
    let mut id = [0u8; 20];
    id[..8].copy_from_slice(prefix.as_bytes());
    for b in &mut id[8..] {
        *b = rand::random_range(b'0'..=b'9');
    }
    Id20::new(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_gets_the_name_and_the_peer_id_together() {
        let mut opts = SessionOptions::default();
        introduce(&mut opts, None);
        assert_eq!(opts.client_name_and_version.as_deref(), Some(NAME));
        let id = opts.peer_id.unwrap().0;
        let version: Vec<u8> = env!("CARGO_PKG_VERSION").split('.').map(|n| n.parse().unwrap()).collect();
        let peer = librqbit::try_decode_peer_id(Id20::new(id));
        let Some(librqbit::PeerId::AzureusStyle(style)) = peer else { panic!("{id:?}") };
        assert_eq!((&id[..3], &style.version[..3], id[7]), (b"-Bo".as_slice(), &version[..], b'-'));

        // config.toml has the last word about the peer id, and about nothing else.
        let mut opts = SessionOptions::default();
        introduce(&mut opts, Some("-XY1234-"));
        assert_eq!(opts.client_name_and_version.as_deref(), Some(NAME));
        assert_eq!(&opts.peer_id.unwrap().0[..8], b"-XY1234-");

        // Anonymous mode has said what it says already, and that is nothing.
        let silent = Id20::new([b'a'; 20]);
        let mut opts = SessionOptions {
            peer_id: Some(silent),
            client_name_and_version: Some(String::new()),
            ..Default::default()
        };
        introduce(&mut opts, Some("-XY1234-"));
        assert_eq!((opts.peer_id, opts.client_name_and_version.as_deref()), (Some(silent), Some("")));
    }
}
