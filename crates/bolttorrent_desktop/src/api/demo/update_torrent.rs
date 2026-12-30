//! "Update the torrent" (issue #196) in the demo. `<name of a torrent> (new version).torrent` has its files and one more,
//! `<name> (another tracker).torrent` the very same ones. What the update of any other source brings is one file more;
//! "refused", "gone" or "read" in its name show the rest the dialog can say.

use anyhow::bail;

use super::{MB, MockFile, State, season};
use crate::api::{Kind, Preview, Source, StateName, UpdateFile, UpdatePlan};

const NEWER: &str = " (new version)";
const ELSEWHERE: &str = " (another tracker)";

/// The next file of a release.
fn next_file(files: &[MockFile]) -> MockFile {
    let folder = files.first().map(|f| f.path[..f.path.len() - 1].to_vec()).unwrap_or_default();
    let name = season::ours("New episode.mkv", "Новая серия.mkv").to_owned();
    MockFile { path: folder.into_iter().chain([name]).collect(), length: (412. * MB) as u64 }
}

impl State {
    /// The files of a torrent named after one of the list.
    pub(super) fn files_like(&self, name: &str) -> Option<Vec<MockFile>> {
        let is_newer = name.ends_with(NEWER);
        let of = name.strip_suffix(NEWER).or_else(|| name.strip_suffix(ELSEWHERE))?;
        let mut files = self.torrents.iter().find(|m| m.t.original_name == of)?.files.clone();
        if is_newer {
            files.push(next_file(&files));
        }
        Some(files)
    }

    pub(super) fn likely_update_of(&self, offered: &Preview) -> Option<String> {
        let new = bolttorrent_core::Offered::new(offered.files.iter().map(|f| (f.path.as_slice(), f.length)));
        let downloads = self.torrents.iter().filter(|m| m.t.kind == Kind::Intake && m.t.direct.is_none());
        let like = downloads.filter_map(|m| {
            let old = m.files.iter().map(|f| (f.path.as_slice(), f.length));
            Some((bolttorrent_core::likeness(&new, old).filter(|l| l.is_half)?.same, m.t.info_hash.clone()))
        });
        like.max().map(|(_, hash)| hash)
    }

    pub(super) fn update_plan(&mut self, hash: &str, source: &Source) -> anyhow::Result<UpdatePlan> {
        let key = source.key().to_owned();
        if key.contains("dn=nobody") {
            bail!("Could not fetch magnet metadata within 60 seconds");
        }
        if key.contains("refused") {
            bail!("The new torrent has none of the files of this one. Add it as a separate torrent");
        }
        let m = self.find(hash)?;
        let (old_name, own) = (m.t.name.clone(), m.t.original_name.clone());
        let file = |f: &MockFile| UpdateFile { path: f.path.join("/"), length: f.length };
        let mut stays: Vec<UpdateFile> = m.files.iter().map(file).collect();
        let new = vec![file(&next_file(&m.files))];
        let (mut gone, mut changed) = (Vec::new(), Vec::new());
        if key.contains("gone") {
            gone = stays.split_off(stays.len().saturating_sub(2).max(1));
            changed.extend(stays.pop().filter(|_| stays.len() > 1));
        }
        let known: u64 = stays.iter().map(|f| f.length).sum();
        let read_bytes = if key.contains("read") { known / 3 } else { 0 };
        Ok(UpdatePlan {
            old: hash.to_owned(),
            old_name,
            info_hash: format!("{:0>40}", bolttorrent_core::direct::id_of(&format!("{hash}{key}"))),
            name: own,
            fetch_bytes: new.iter().chain(&changed).map(|f| f.length).sum(),
            stays,
            new,
            changed,
            gone,
            known_bytes: known - read_bytes,
            read_bytes,
            leaves_none: false,
        })
    }

    pub(super) fn update_torrent(&mut self, hash: &str, source: &Source) -> anyhow::Result<UpdatePlan> {
        let plan = self.update_plan(hash, source)?;
        let m = self.find(hash)?;
        m.files.push(next_file(&m.files));
        let more: u64 = plan.new.iter().map(|f| f.length).sum();
        m.t.info_hash.clone_from(&plan.info_hash);
        (m.t.total_bytes, m.t.selected_bytes) = (m.t.total_bytes + more, m.t.selected_bytes + more);
        (m.t.finished, m.t.finished_unix) = (false, None);
        if m.t.state != StateName::Paused {
            m.t.state = StateName::Downloading;
            m.down_base = 9.4 * MB;
        }
        self.emit();
        Ok(plan)
    }
}
