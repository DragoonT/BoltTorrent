use std::{borrow::Cow, net::SocketAddr, str::FromStr};

use anyhow::Context;

use crate::hash_id::{Id20, Id32};

/// The most file indexes taken from a link's `so=`, and the highest one. A range is written in a
/// few characters (`so=0-9999999999`), so the link must not decide how much memory it takes.
const MAX_SELECT_ONLY: usize = 1_000_000;

/// A parsed magnet link.
pub struct Magnet {
    id20: Option<Id20>,
    id32: Option<Id32>,
    pub trackers: Vec<String>,
    pub name: Option<String>,
    select_only: Option<Vec<usize>>,
    /// `ws=`: web seed URLs (BEP 19), as given.
    pub web_seeds: Vec<String>,
    /// `x.pe=`: peer addresses to try first. Only `ip:port` and `[ipv6]:port` are kept; host
    /// names are left out (resolving them would tell a DNS server about the torrent).
    pub peer_addrs: Vec<SocketAddr>,
}

#[derive(thiserror::Error, Debug)]
pub enum MagnetError {
    #[error("magnet link has neither v1 (btih) nor v2 (btmh) info hash")]
    NoInfoHash,
}

/// A magnet link whose first `?` some browser or desktop percent-encoded, sometimes with all that
/// follows, as it was meant (issue #126). Any other link comes back as it is: an encoded `&` or
/// `?` in the address of a tracker belongs to that address.
pub fn mended_magnet(link: &str) -> Cow<'_, str> {
    let is = |from: usize, what: &str| {
        link.get(from..from + what.len()).is_some_and(|s| s.eq_ignore_ascii_case(what))
    };
    if !is(0, "magnet:%3f") {
        return Cow::Borrowed(link);
    }
    let rest = &link["magnet:%3f".len()..];
    if rest.contains('=') {
        return Cow::Owned(format!("magnet:?{rest}"));
    }
    // All of it was encoded once more, so it is decoded once.
    let (bytes, mut out, mut i) = (rest.as_bytes(), Vec::with_capacity(rest.len()), 0);
    while let Some(&byte) = bytes.get(i) {
        let mut one = [0];
        let encoded = byte == b'%'
            && bytes.get(i + 1..i + 3).is_some_and(|two| hex::decode_to_slice(two, &mut one).is_ok());
        out.push(if encoded { one[0] } else { byte });
        i += if encoded { 3 } else { 1 };
    }
    Cow::Owned(format!("magnet:?{}", String::from_utf8_lossy(&out)))
}

impl Magnet {
    pub fn as_id20(&self) -> Option<Id20> {
        self.id20
    }

    pub fn as_id32(&self) -> Option<Id32> {
        self.id32
    }
    pub fn get_select_only(&self) -> Option<Vec<usize>> {
        self.select_only.clone()
    }

    pub fn from_id20(id20: Id20, trackers: Vec<String>, select_only: Option<Vec<usize>>) -> Self {
        Self {
            id20: Some(id20),
            id32: None,
            trackers,
            name: None,
            select_only,
            web_seeds: Vec::new(),
            peer_addrs: Vec::new(),
        }
    }

    pub fn new(
        id20: Option<Id20>,
        id32: Option<Id32>,
        trackers: Vec<String>,
        select_only: Option<Vec<usize>>,
    ) -> Result<Self, MagnetError> {
        if id20.is_none() && id32.is_none() {
            return Err(MagnetError::NoInfoHash);
        }
        Ok(Self {
            id20,
            id32,
            trackers,
            name: None,
            select_only,
            web_seeds: Vec::new(),
            peer_addrs: Vec::new(),
        })
    }

    /// Parse a magnet link.
    pub fn parse(url: &str) -> anyhow::Result<Magnet> {
        if url.len() == 40
            && let Ok(id20) = Id20::from_str(url)
        {
            return Ok(Magnet {
                id20: Some(id20),
                id32: None,
                name: None,
                trackers: vec![],
                select_only: None,
                web_seeds: Vec::new(),
                peer_addrs: Vec::new(),
            });
        }
        let url = url::Url::parse(&mended_magnet(url)).context("magnet link must be a valid URL")?;
        if url.scheme() != "magnet" {
            anyhow::bail!("expected scheme magnet");
        }
        // `xt.1`, `xt.2`, ... may be other torrents: the first of them, and only without a plain one.
        let numbered = !url.query_pairs().any(|(key, value)| {
            key == "xt" && (value.starts_with("urn:btih:") || value.starts_with("urn:btmh:1220"))
        });
        let mut info_hash_found = false;
        let mut id20: Option<Id20> = None;
        let mut id32: Option<Id32> = None;
        let mut name: Option<String> = None;
        let mut trackers = Vec::<String>::new();
        let mut files = Vec::<usize>::new();
        let mut web_seeds = Vec::<String>::new();
        let mut peer_addrs = Vec::<SocketAddr>::new();
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                k if k == "xt" || numbered && k.starts_with("xt.") && !info_hash_found => {
                    if let Some(ih) = value.as_ref().strip_prefix("urn:btih:") {
                        let i = Id20::from_str(ih)?;
                        id20.replace(i);
                        info_hash_found = true;
                    } else if let Some(ih) = value.as_ref().strip_prefix("urn:btmh:1220") {
                        let i = Id32::from_str(ih)?;
                        id32.replace(i);
                        info_hash_found = true;
                    }
                    // Another network's (`urn:sha1:`, `urn:ed2k:`): of no use here, and no harm.
                }
                // `tr.1`, `tr.2`, ... number the trackers in some links.
                k if k == "tr" || k.starts_with("tr.") => trackers.push(value.into()),
                k if k == "ws" || k.starts_with("ws.") => {
                    let ws = value.trim();
                    if !ws.is_empty() && !web_seeds.iter().any(|w| w == ws) {
                        web_seeds.push(ws.to_owned());
                    }
                }
                k if k == "x.pe" || k.starts_with("x.pe.") => {
                    if let Ok(addr) = value.trim().parse::<SocketAddr>()
                        && addr.port() != 0
                        && !peer_addrs.contains(&addr)
                    {
                        peer_addrs.push(addr);
                    }
                }
                "dn" if !value.is_empty() => name = Some(value.into_owned()),
                "dn" => {}
                "so" => {
                    // Process 'so' values, but silently ignore any which fail parsing
                    for file_desc in value.split(',') {
                        if file_desc.is_empty() {
                            continue;
                        }
                        // Handling ranges of file indices
                        if let Some((start, end)) = file_desc.split_once('-') {
                            let maybe_start_idx: Result<usize, _> = start.parse();
                            let maybe_end_idx: Result<usize, _> = end.parse();
                            if let (Ok(start_idx), Ok(end_idx)) = (maybe_start_idx, maybe_end_idx) {
                                let room = MAX_SELECT_ONLY.saturating_sub(files.len());
                                files.extend((start_idx..=end_idx.min(MAX_SELECT_ONLY)).take(room));
                            }
                        } else {
                            // Handling single file index
                            let idx = file_desc.parse();
                            if let Ok(idx) = idx {
                                files.push(idx);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        match info_hash_found {
            true => Ok(Magnet {
                id20,
                id32,
                trackers,
                name,
                select_only: if files.is_empty() { None } else { Some(files) },
                web_seeds,
                peer_addrs,
            }),
            false => {
                anyhow::bail!("did not find infohash")
            }
        }
    }
}

impl std::fmt::Display for Magnet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "magnet:")?;
        let mut write_ampersand = {
            let mut written_so_far = 0;
            move |f: &mut std::fmt::Formatter<'_>| -> core::fmt::Result {
                if written_so_far == 0 {
                    write!(f, "?")?;
                } else {
                    write!(f, "&")?;
                }
                written_so_far += 1;
                Ok(())
            }
        };
        if let Some(id20) = self.id20 {
            write_ampersand(f)?;
            write!(f, "xt=urn:btih:{}", id20.as_string(),)?;
        }
        if let Some(id32) = self.id32 {
            write_ampersand(f)?;
            write!(f, "xt=urn:btmh:1220{}", id32.as_string(),)?;
        }
        for tracker in self.trackers.iter() {
            write_ampersand(f)?;
            write!(f, "tr={tracker}")?;
        }
        if let Some(select_only) = &self.select_only
            && !select_only.is_empty()
        {
            write_ampersand(f)?;
            write!(f, "so=")?;
            for (index, file) in select_only.iter().enumerate() {
                if index > 0 {
                    write!(f, ",")?; // Add a comma before all but the first index
                }
                write!(f, "{file}")?;
            }
        }
        for ws in self.web_seeds.iter() {
            write_ampersand(f)?;
            let ws: String = url::form_urlencoded::byte_serialize(ws.as_bytes()).collect();
            write!(f, "ws={ws}")?;
        }
        for peer in self.peer_addrs.iter() {
            write_ampersand(f)?;
            write!(f, "x.pe={peer}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::Id20;

    use super::Magnet;

    #[test]
    fn test_parse_magnet_as_url() {
        let magnet = "magnet:?xt=urn:btih:a621779b5e3d486e127c3efbca9b6f8d135f52e5&dn=rutor.info_%D0%92%D0%BE%D0%B9%D0%BD%D0%B0+%D0%B1%D1%83%D0%B4%D1%83%D1%89%D0%B5%D0%B3%D0%BE+%2F+The+Tomorrow+War+%282021%29+WEB-DLRip+%D0%BE%D1%82+MegaPeer+%7C+P+%7C+NewComers&tr=udp://opentor.org:2710&tr=udp://opentor.org:2710&tr=http://retracker.local/announce";
        dbg!(url::Url::parse(magnet).unwrap());
    }

    #[test]
    fn test_parse_magnet_v2() {
        use super::Magnet;
        use crate::magnet::Id32;
        use std::str::FromStr;
        let magnet = "magnet:?xt=urn:btmh:1220caf1e1c30e81cb361b9ee167c4aa64228a7fa4fa9f6105232b28ad099f3a302e&dn=bittorrent-v2-test
";
        let info_hash =
            Id32::from_str("caf1e1c30e81cb361b9ee167c4aa64228a7fa4fa9f6105232b28ad099f3a302e")
                .unwrap();
        let m = Magnet::parse(magnet).unwrap();
        assert!(m.as_id32() == Some(info_hash));
    }

    #[test]
    fn select_only_web_seeds_and_peers() {
        let m = Magnet::parse(
            "magnet:?xt=urn:btih:a621779b5e3d486e127c3efbca9b6f8d135f52e5\
             &so=0,2,4-6&ws=http%3A%2F%2Fmirror.example%2Ffiles%2F&ws=https://m2.example/x.iso\
             &x.pe=10.0.0.5:6881&x.pe=[2001:db8::1]:51413&x.pe=tracker.example:80&x.pe=1.2.3.4:0\
             &tr=wss%3A%2F%2Ftracker.webtorrent.dev&tr.1=udp://t:1337",
        )
        .unwrap();
        assert_eq!(m.get_select_only(), Some(vec![0, 2, 4, 5, 6]));
        assert_eq!(
            m.web_seeds,
            vec!["http://mirror.example/files/", "https://m2.example/x.iso"]
        );
        assert_eq!(
            m.peer_addrs,
            vec![
                "10.0.0.5:6881".parse().unwrap(),
                "[2001:db8::1]:51413".parse().unwrap()
            ]
        );
        // WebTorrent trackers stay text here; the session leaves them out.
        assert_eq!(
            m.trackers,
            vec!["wss://tracker.webtorrent.dev", "udp://t:1337"]
        );
        let again = Magnet::parse(&m.to_string()).unwrap();
        assert_eq!(again.web_seeds, m.web_seeds);
        assert_eq!(again.peer_addrs, m.peer_addrs);
    }

    #[test]
    fn a_huge_select_only_range_takes_little_memory() {
        let parse = |so: &str| {
            Magnet::parse(&format!(
                "magnet:?xt=urn:btih:a621779b5e3d486e127c3efbca9b6f8d135f52e5&so={so}"
            ))
            .unwrap()
            .get_select_only()
        };
        for so in [
            "0-9999999999",
            "0-18446744073709551615",
            "0-999999,0-999999,0-999999",
        ] {
            let files = parse(so).unwrap();
            assert!(files.len() <= super::MAX_SELECT_ONLY, "{so}: {}", files.len());
            assert_eq!(files[..3], [0, 1, 2], "{so}");
        }
        assert_eq!(parse("9999999998-9999999999"), None);
        assert_eq!(parse("5-2"), None);
        assert_eq!(parse("3,1-2"), Some(vec![3, 1, 2]));
    }

    #[test]
    fn base32_hashes_in_any_case() {
        let hex = "a621779b5e3d486e127c3efbca9b6f8d135f52e5";
        let b32 = data_encoding::BASE32.encode(&Id20::from_str(hex).unwrap().0);
        assert_eq!(b32.len(), 32);
        for text in [b32.clone(), b32.to_lowercase()] {
            let m = Magnet::parse(&format!("magnet:?xt=urn:btih:{text}")).unwrap();
            assert_eq!(m.as_id20().unwrap().as_string(), hex);
        }
        // 56 base32 characters of a v2 hash: 35 bytes, not a hash of 32.
        let bad = format!("magnet:?xt=urn:btmh:1220{}", "A".repeat(56));
        assert!(Magnet::parse(&bad).is_err());
    }

    /// Issue #125.
    #[test]
    fn hashes_of_other_networks_are_passed_over() {
        let hex = "a621779b5e3d486e127c3efbca9b6f8d135f52e5";
        let (ours, sha1, ed2k) =
            (format!("xt=urn:btih:{hex}"), "xt=urn:sha1:AAAA", "xt=urn:ed2k:bbbb");
        for link in [
            format!("magnet:?{ours}&{sha1}&{ed2k}&dn=a"),
            format!("magnet:?{sha1}&{ours}&{ed2k}&dn=a"),
            format!("magnet:?{ed2k}&{sha1}&dn=a&{ours}"),
            format!("magnet:?xt.1=urn:sha1:AAAA&xt.2=urn:btih:{hex}&dn=a"),
            format!("magnet:?xt.1=urn:btih:{}&{ours}&xt.2=urn:btih:{}&dn=a", "0".repeat(40), "1".repeat(40)),
        ] {
            let m = Magnet::parse(&link).unwrap();
            assert_eq!(m.as_id20().unwrap().as_string(), hex, "{link}");
            assert_eq!(m.name.as_deref(), Some("a"));
        }
        let v2 = format!("magnet:?xt.1=urn:btih:{hex}&xt=urn:btmh:1220{}", "ab".repeat(32));
        assert_eq!(Magnet::parse(&v2).unwrap().as_id20(), None);
        for none in [ed2k, sha1, "xt=", "xt=urn:btih", "dn=a", ""] {
            let e = Magnet::parse(&format!("magnet:?{none}")).err().unwrap();
            assert!(e.to_string().contains("did not find infohash"), "{none}: {e:#}");
        }
        assert!(Magnet::parse("magnet:?xt=urn:btih:nonsense").is_err());
    }

    /// Issue #126.
    #[test]
    fn an_encoded_question_mark_is_read() {
        use super::mended_magnet;
        let hex = "a621779b5e3d486e127c3efbca9b6f8d135f52e5";
        let tracker = "http://t.example/ann?key=1&more=2";
        let tr = "http%3A%2F%2Ft.example%2Fann%3Fkey%3D1%26more%3D2";
        let good = format!("magnet:?xt=urn:btih:{hex}&dn=A+B%26C&tr={tr}");
        let all: String = good["magnet:".len()..]
            .bytes()
            .map(|b| if b.is_ascii_alphanumeric() { char::from(b).to_string() } else { format!("%{b:02X}") })
            .collect();
        for link in [
            good.clone(),
            good.replacen('?', "%3F", 1),
            good.replacen('?', "%3f", 1),
            format!("magnet:{all}"),
        ] {
            assert_eq!(mended_magnet(&link), good);
            let m = Magnet::parse(&link).unwrap();
            assert_eq!(m.as_id20().unwrap().as_string(), hex);
            assert_eq!((m.name.as_deref(), &m.trackers[..]), (Some("A B&C"), &[tracker.to_owned()][..]));
        }
        // Whatever a stranger writes, and wherever it is cut, it is read or refused.
        let odd = format!("magnet:%3Fxt%3Durn%3Abtih%3A{hex}%26dn%3D%D0%%zé%2");
        for whole in [odd.as_str(), &good, "MAGNET:%3F%", "magnét:%3F", "магнит", "magnet:%3é"] {
            for (at, _) in whole.char_indices() {
                let _ = (Magnet::parse(&whole[..at]), Magnet::parse(&whole[at..]));
            }
        }
        assert_eq!(Magnet::parse(&odd).unwrap().as_id20().unwrap().as_string(), hex);
    }

    #[test]
    fn test_magnet_to_string() {
        let id20 = Id20::from_str("a621779b5e3d486e127c3efbca9b6f8d135f52e5").unwrap();
        assert_eq!(
            &Magnet::from_id20(id20, Default::default(), None).to_string(),
            "magnet:?xt=urn:btih:a621779b5e3d486e127c3efbca9b6f8d135f52e5"
        );

        assert_eq!(
            &Magnet::from_id20(id20, vec!["foo".to_string(), "bar".to_string()], None).to_string(),
            "magnet:?xt=urn:btih:a621779b5e3d486e127c3efbca9b6f8d135f52e5&tr=foo&tr=bar"
        );

        assert_eq!(
            &Magnet::from_id20(id20, Default::default(), Some(vec![1, 2, 3])).to_string(),
            "magnet:?xt=urn:btih:a621779b5e3d486e127c3efbca9b6f8d135f52e5&so=1,2,3"
        );
    }
}
