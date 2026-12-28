//! The folder for parts of files left out (issues #55, #180) on the disk, above all the hidden one beside the downloads:
//! what it is called, how it is made and when it goes, and the names no torrent may have because of it.

use super::{naming::hide, *};

/// The folder for parts of files left out beside the downloads saved in `base` (issue #180).
pub(crate) fn parts_beside(base: &Path) -> PathBuf {
    base.join(PARTS_FOLDER)
}

/// It is one of those, by its name: a record says it after a move, an import or an older version too. Also when it
/// is a path of another system.
pub(crate) fn is_beside(folder: &Path) -> bool {
    let text = folder.to_string_lossy();
    text.rsplit(['/', '\\']).next() == Some(PARTS_FOLDER)
}

/// A name a drive may take for one of the folders BoltTorrent keeps its own small files in (`KEPT_FOLDER`,
/// `PARTS_FOLDER`): a torrent with such a one in it could write into the parts of others, or read them. In any case, with
/// what Windows drops at the end, the letters a Mac's drive passes over, and the short names Windows gives.
pub(crate) fn is_ours(name: &str) -> bool {
    let name = as_a_drive_reads(name);
    // BOLTTO~1, and from the fifth of them on BO3F2A~1.
    let is_short = name.split_once('~').is_some_and(|(stem, number)| {
        let is_hashed = stem.len() == 6 && stem.starts_with("bo") && stem.bytes().skip(2).all(|b| b.is_ascii_hexdigit());
        (stem == "boltto" || is_hashed) && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
    });
    name == KEPT_FOLDER || name == PARTS_FOLDER || is_short
}

/// It is the name of the folder for parts beside a download, however it is written.
pub(crate) fn is_parts_name(name: &str) -> bool {
    as_a_drive_reads(name) == PARTS_FOLDER
}

fn as_a_drive_reads(name: &str) -> String {
    let unseen = |c: &char| {
        matches!(c, '\u{ad}' | '\u{34f}' | '\u{180b}'..='\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}')
    };
    // The long s is an s to a drive that ignores case.
    let folded = name.chars().filter(|c| !unseen(c)).flat_map(char::to_lowercase);
    let mut name: String = folded.map(|c| if c == 'ſ' { 's' } else { c }).collect();
    name.truncate(name.trim_end_matches(['.', ' ']).len());
    name
}

/// Something else has the name of the folder beside the downloads: a file, or a link, which is never followed.
pub(crate) fn is_name_taken(folder: &Path) -> bool {
    is_beside(folder) && std::fs::symlink_metadata(folder).is_ok_and(|m| !m.is_dir())
}

/// Makes the folder of a torrent in the folder for parts. The one beside the downloads is hidden, and another torrent
/// that leaves may remove it, empty, at this very moment.
pub(crate) fn make_parts_dir(dir: &Path) -> std::io::Result<()> {
    use std::io::ErrorKind::{NotFound, PermissionDenied};
    let folder = dir.parent().filter(|f| is_beside(f));
    if folder.is_some_and(is_name_taken) {
        return Err(std::io::Error::other(format!("{} is not a folder", dir.parent().unwrap_or(dir).display())));
    }
    let mut tries = 0;
    loop {
        match std::fs::create_dir_all(dir) {
            // Windows denies what is asked of a folder on its way out. A folder nobody may write to says the same.
            Err(e)
                if folder.is_some()
                    && (e.kind() == NotFound && tries < 200 || e.kind() == PermissionDenied && tries < 20) =>
            {
                tries += 1;
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(e) => return Err(e),
            Ok(()) => break,
        }
    }
    if let Some(folder) = folder {
        hide(folder);
    }
    Ok(())
}

/// The folder beside the downloads goes when nothing is left in it. Any other one is the person's own.
pub(crate) fn drop_parts_folder(folder: &Path) {
    if is_beside(folder) && !is_name_taken(folder) {
        let _ = std::fs::remove_dir(folder);
    }
}

/// Whether parts can be written into the folder beside the downloads. It is there afterwards only if it was before.
/// Where they are saved is made by the download itself: nothing is asked of a folder that is not there yet.
pub(crate) fn can_hold_parts(folder: &Path) -> anyhow::Result<()> {
    ensure!(!is_name_taken(folder), "{} is not a folder", folder.display());
    if !folder.parent().is_some_and(Path::is_dir) {
        return Ok(());
    }
    let tried = (|| {
        std::fs::create_dir_all(folder)?;
        hide(folder);
        tempfile::Builder::new().prefix(".bolttorrent-").tempfile_in(folder)?.close()
    })();
    drop_parts_folder(folder);
    tried.with_context(|| format!("Could not write to {}", folder.display()))
}
