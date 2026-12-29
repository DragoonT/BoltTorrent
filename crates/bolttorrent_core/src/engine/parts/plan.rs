//! What is to be done for one download whose parts are not where they belong (`plan`), and the small files written and
//! hashed for it (`write_parts`). Nothing of the list is changed here.

use super::*;

/// A file left out whose parts go into the folder.
pub(super) struct Item {
    pub(super) index: usize,
    pub(super) length: u64,
    pub(super) ends: KeptEnds,
    /// What they are taken from. None: nothing of it is anywhere, or it is in its place already.
    pub(super) from: Option<From>,
    /// Its own place in the torrent's folder, when the record has it in `.unwanted` and it is to
    /// leave that.
    pub(super) own: Option<Vec<String>>,
}

pub(super) struct From {
    pub(super) path: PathBuf,
    pub(super) stamp: Stamp,
    /// The folder it is in, and its path there: a folder left empty behind it goes.
    pub(super) root: PathBuf,
    pub(super) rel: PathBuf,
    /// It is a small file itself, in another folder.
    pub(super) is_part: bool,
}

impl Item {
    /// What it is taken from is as it was when it was read, and where nothing was is nothing. Asks
    /// for names, sizes and times only.
    pub(super) fn is_as_read(&self, seed: &Seed, meta: &Metainfo) -> bool {
        match &self.from {
            Some(from) => {
                matches!(Stamp::at(&from.path), Ok(Some(now)) if now.unchanged(&from.stamp))
            }
            None if seed.part_of(self.index).is_some() => true,
            None => meta.files.iter().filter(|f| f.index == self.index).all(|f| {
                let own = seed.file_folder(f.index).join(f.path.iter().collect::<PathBuf>());
                crate::disk::names_of(&own, &with_incomplete(seed))
                    .iter()
                    .all(|p| std::fs::symlink_metadata(p).is_err())
            }),
        }
    }
}

/// The endings a file of the download may have; the one other clients give is always among them.
fn with_incomplete(seed: &Seed) -> Endings {
    let mut endings = seed.endings();
    if !endings.all().any(|e| e == INCOMPLETE_EXT) {
        endings.before.push(INCOMPLETE_EXT.to_owned());
    }
    endings
}

/// The pieces of the file with a byte of another file in them: the first and the last at most.
pub(super) fn shared_pieces(layout: &TorrentLayout, index: usize) -> BTreeSet<u32> {
    let own = layout.pieces_of_file(index);
    [own.start, own.end.saturating_sub(1)]
        .into_iter()
        .filter(|p| own.contains(p) && layout.files_of_piece(*p).any(|f| f != index))
        .collect()
}

/// Between its ends the file has only zeros, or it ends inside them: a download made it and wrote
/// nothing else to it. False as well when it cannot be read, or the reading was stopped. What the
/// drive has no room for is not read; a file with all of its room takes as long as it is large.
pub(in crate::engine) fn has_only_ends(
    path: &Path,
    ends: &KeptEnds,
    length: u64,
    stop: &dyn Fn() -> bool,
) -> bool {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let gone = ends.gone(length);
    let read = || -> std::io::Result<bool> {
        let mut file = std::fs::File::open(path)?;
        let to = gone.end.min(file.metadata()?.len());
        let mut buf = vec![0; 1 << 20];
        let mut at = gone.start;
        while let Some(next) = crate::disk::next_written(&file, at, to) {
            if stop() {
                return Ok(false);
            }
            file.seek(SeekFrom::Start(next))?;
            let most = usize::try_from(to - next).unwrap_or(usize::MAX).min(buf.len());
            let n = file.read(&mut buf[..most])?;
            if n == 0 {
                break;
            }
            if buf[..n].iter().any(|b| *b != 0) {
                return Ok(false);
            }
            at = next + n as u64;
        }
        Ok(true)
    };
    read().unwrap_or(false)
}

/// It takes hardly more room than its ends, as a file a download made for those does. A copy of
/// one, or one on a drive that knows no such files, takes all of its size.
pub(in crate::engine) fn is_hollow(path: &Path, ends: &KeptEnds) -> bool {
    std::fs::metadata(path).is_ok_and(|m| {
        crate::disk::is_sparse(&m)
            && crate::disk::room_taken(path, m.len()) <= ends.stored() + ROOM_STEPS
    })
}

/// The file has nothing but the ends of the pieces it shares, and is no file of the user's: it has
/// the name of an unfinished file, or its own and was made hollow. Whatever has more in it stays,
/// also when the download knows of no whole piece there: what another client put into it may never
/// have been read here. So does one that is whole, however small: it was wanted once, or is
/// somebody's.
fn is_leftover(
    path: &Path,
    own: &Path,
    f: &PreviewFile,
    ends: &KeptEnds,
    layout: &TorrentLayout,
    have: &[u8],
    stop: &dyn Fn() -> bool,
) -> bool {
    let (index, length) = (f.index, f.length);
    if path == own {
        if layout.pieces_of_file(index).all(|p| has(have, p)) {
            return false;
        }
        // One cut short inside its first piece, which was hashed with it.
        let is_head = std::fs::metadata(path).is_ok_and(|m| m.len() <= ends.head && m.len() < length)
            && has(have, layout.pieces_of_file(index).start);
        if !is_head && !is_hollow(path, ends) {
            return false;
        }
    }
    has_only_ends(path, ends, length, stop)
}

/// What is to be done for a download. None: nothing but to note that it was looked at. Blocks, for as
/// long as it takes to read the files left over: never with `op_lock` held.
pub(super) fn plan(
    seed: &Seed,
    meta: &Metainfo,
    layout: &TorrentLayout,
    have: &[u8],
    aim: &Aim,
    stop: &dyn Fn() -> bool,
) -> anyhow::Result<Option<Vec<Item>>> {
    let target = aim.folder.as_path();
    let chosen = |index: usize| seed.only_files.as_ref().is_none_or(|c| c.contains(&index));
    let endings = with_incomplete(seed);
    let (mut items, mut is_needed) = (Vec::new(), false);
    for f in meta.files.iter().filter(|f| f.length > 0 && !chosen(f.index)) {
        if meta.deleted.contains_key(&f.index) {
            continue;
        }
        let mut item = Item {
            index: f.index,
            length: f.length,
            ends: layout.kept_ends(f.index),
            from: None,
            own: outside(&f.path),
        };
        if let Some((old, ends)) = seed.part_of(f.index) {
            let dir = seed.parts.as_ref().map(|p| p.folder.clone()).unwrap_or_default();
            if dir == target {
                continue;
            }
            ensure!(
                !crate::disk::same_folder(&dir, target)?,
                "{} and {} are one folder",
                dir.display(),
                target.display()
            );
            // Another folder is named now: what is there goes along, or is in the new one already.
            item.ends = ends;
            // One that cannot be read now is there all the same: an error, and the list keeps it.
            if let Some(stamp) = Stamp::at(&old)? {
                let rel = old.strip_prefix(&dir).map(Path::to_owned).unwrap_or_default();
                item.from = Some(From { path: old, stamp, root: dir, rel, is_part: true });
            }
            is_needed = true;
            items.push(item);
            continue;
        }
        if item.ends.stored() == 0 || aim.follow_only || aim.leave_aside && item.own.is_some() {
            continue;
        }
        let root = seed.file_folder(f.index).to_owned();
        let rel: PathBuf = f.path.iter().collect();
        let own = root.join(&rel);
        let is_there = crate::disk::names_of(&own, &endings)
            .iter()
            .any(|p| std::fs::symlink_metadata(p).is_ok());
        if !is_there {
            // It is made there, when a piece it shares comes.
            is_needed |= shared_pieces(layout, f.index).iter().any(|p| !has(have, *p));
            items.push(item);
            continue;
        }
        let Some((path, _)) = the_one(&own, &endings, f.length) else {
            continue;
        };
        if is_leftover(&path, &own, f, &item.ends, layout, have, stop)
            && let Some(stamp) = Stamp::at(&path)?
        {
            let rel = path.strip_prefix(&root).map(Path::to_owned).unwrap_or(rel);
            item.from = Some(From { path, stamp, root, rel, is_part: false });
            is_needed = true;
            items.push(item);
        }
    }
    Ok(is_needed.then_some(items))
}

/// A download out of its session, and what is to be done for it.
pub(super) struct Work {
    pub(super) seed: Seed,
    pub(super) bytes: Bytes,
    pub(super) meta: Metainfo,
    pub(super) layout: TorrentLayout,
    /// The pieces it has.
    pub(super) have: Vec<u8>,
    pub(super) items: Vec<Item>,
}

/// Writes the small files into `target` and hashes every shared piece the download has, read as it
/// will be read from now on. An error: nothing has changed. Blocks.
pub(super) fn write_parts(work: &Work, target: &Path, data: &Path) -> anyhow::Result<Record> {
    let Work { seed, bytes, meta, layout, have, items } = work;
    // The one beside the download is made with the first small file.
    ensure!(is_beside(target) || target.is_dir(), "The folder {} is not there", target.display());
    let record = Record {
        hash: seed.info_hash.clone(),
        target: target.to_owned(),
        files: items
            .iter()
            .map(|i| Entry {
                index: i.index,
                from: i.from.as_ref().map(|f| f.path.clone()),
                stamp: i.from.as_ref().map(|f| f.stamp.clone()),
                root: i.from.as_ref().map(|f| f.root.clone()).unwrap_or_default(),
                rel: i.from.as_ref().map(|f| f.rel.clone()).unwrap_or_default(),
            })
            .collect(),
    };
    let written = (|| {
        record.save(data)?;
        let mut pieces = BTreeSet::new();
        for item in items {
            let Some(from) = &item.from else { continue };
            let to = part_path(target, &seed.info_hash, item.index);
            if from.is_part {
                record::copy(&from.path, &to)?;
                if is_beside(target) {
                    // A piece that was damaged before is no reason to leave them behind on another drive.
                    continue;
                }
            } else {
                drop_files::write_side(&from.path, &to, &item.ends, item.length)?;
            }
            pieces.extend(shared_pieces(layout, item.index).into_iter().filter(|p| has(have, *p)));
        }
        #[cfg(test)]
        tests::reached(&seed.info_hash, tests::At::Written);
        let mut kept: BTreeMap<usize, (PathBuf, KeptEnds)> = meta
            .files
            .iter()
            .filter_map(|f| Some((f.index, seed.part_of(f.index)?)))
            .collect();
        kept.extend(
            items.iter().map(|i| (i.index, (part_path(target, &seed.info_hash, i.index), i.ends))),
        );
        let pieces: Vec<u32> = pieces.into_iter().collect();
        let whole = read_only(seed, bytes, meta, &kept)?.check_pieces(&pieces)?;
        ensure!(
            whole.iter().all(|w| *w),
            "A piece its files share is damaged on the disk. Check the files first"
        );
        for item in items {
            if let Some(from) = &item.from {
                ensure!(
                    Stamp::at(&from.path)?.is_some_and(|now| now.unchanged(&from.stamp)),
                    "{} changed meanwhile",
                    from.path.display()
                );
            }
        }
        anyhow::Ok(())
    })();
    if let Err(e) = written {
        record.undo(data, seed);
        return Err(e);
    }
    Ok(record)
}

/// The torrent's files to read: those in `kept` from their small files, the others where the list
/// has them.
fn read_only(
    seed: &Seed,
    bytes: &Bytes,
    meta: &Metainfo,
    kept: &BTreeMap<usize, (PathBuf, KeptEnds)>,
) -> anyhow::Result<ReadOnlyCheck> {
    let place = |index: usize| -> Option<PathBuf> {
        if let Some((path, _)) = kept.get(&index) {
            return Some(path.clone());
        }
        let file = meta.files.iter().find(|f| f.index == index)?;
        let path = seed.file_folder(index).join(file.path.iter().collect::<PathBuf>());
        crate::disk::names_of(&path, &meta.endings).into_iter().find(|p| p.is_file())
    };
    let deleted = meta.deleted.iter().map(|(i, d)| (*i, d.kept));
    let ends = deleted.chain(kept.iter().map(|(i, (_, ends))| (*i, *ends)));
    Ok(ReadOnlyCheck::new(bytes.clone(), seed.name_rules(), |index, _| place(index))?.kept(ends))
}
