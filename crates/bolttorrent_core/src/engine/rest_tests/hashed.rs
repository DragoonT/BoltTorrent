//! Issue #72: which pieces the program takes as hashed after its next start, with the option "Seed at
//! once, check each piece on its first upload" on. What tells is damage nobody can see from outside:
//! a byte changed, the size and the time as they were. A piece that counts as hashed is read with it,
//! one that is hashed again is not given out.

use tokio::io::AsyncReadExt;

use super::*;

/// Every file as it was an hour ago.
fn age(folder: &Path) {
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            age(&path);
        } else {
            let file = std::fs::File::options().write(true).open(path).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
        }
    }
}

impl Bench {
    /// The program ends and starts again.
    async fn restart(&mut self, seed: &Seed) {
        stop(&self.sessions).await;
        self.sessions.intake =
            Some(session_with_slots(&self.root, "session-intake", 1).await);
        let sh = self.sh();
        sh.view.lock().sessions = self.sessions.clone();
        sh.verified.lock().clear();
        sh.layouts.lock().clear();
        self.attach(seed, Vec::new()).await;
        self.until("it runs", || self.is_live(seed)).await;
    }

    fn is_live(&self, seed: &Seed) -> bool {
        torrent_handle(self.sessions.get(Kind::Intake), &seed.info_hash).is_some_and(|h| {
            let stats = h.stats();
            matches!(stats.state, TorrentStatsState::Live) && stats.finished && stats.rest.is_none()
        })
    }

    /// Changes a byte in the file, under the name the list has for it.
    fn damage_unseen(&self, seed: &Seed, index: usize) {
        let now = self.sh().seed(&seed.info_hash).unwrap();
        let (_, meta) = read_seed_metainfo(&now).unwrap();
        let file = meta.files.iter().find(|f| f.index == index).unwrap();
        let path = now.file_folder(index).join(file.path.iter().collect::<PathBuf>());
        let time = std::fs::metadata(&path).unwrap().modified().unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[PIECE + 5] ^= 0xFF;
        std::fs::write(&path, bytes).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(time).unwrap();
    }

    /// Whether the pieces of the file count as hashed.
    async fn counts_as_hashed(&self, seed: &Seed, index: usize) -> bool {
        self.damage_unseen(seed, index);
        let mut stream = self.handle(seed).stream(index).await.unwrap();
        stream.read_to_end(&mut Vec::new()).await.is_ok()
    }
}

/// A full check has hashed every piece. Then something is done with the torrent, and the program
/// starts again: which of a.bin and c.bin are hashed before their upload?
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_program_does_with_a_torrent_and_its_hashes() {
    let cases = [
        ("nothing", [true, true]),
        ("a recheck", [true, true]),
        ("a pause", [true, true]),
        ("a.bin renamed", [false, true]),
        ("moved", [false, false]),
        ("moved and back", [false, false]),
        ("marked complete by hand", [false, false]),
        ("removed and brought back", [false, false]),
        ("a copy in another folder", [false, false]),
    ];
    for (what, hashed) in cases {
        let dir = tempfile::tempdir().unwrap();
        let mut b = Bench::new(dir.path(), 1).await;
        b.sh().store.lock().settings.behaviour.verify_on_upload = true;
        let made = files(0);
        let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
        for (rel, data) in &made {
            put_file(&b.engine, &seed, rel, data);
        }
        age(&seed.folder);
        b.attach(&seed, Vec::new()).await;
        b.until("it is checked", || b.is_live(&seed)).await;
        assert_eq!(b.handle(&seed).unverified_pieces(), 0, "{what}");
        assert!(b.saved(&seed, "hashed"), "{what}");
        b.restart(&seed).await;
        assert_eq!(u64::from(b.handle(&seed).unverified_pieces()), PIECES, "{what}: taken on trust");

        let hash = seed.info_hash.clone();
        let e = &b.engine;
        let (home, other) = (seed.folder.clone(), b.root.join("other"));
        match what {
            "a recheck" => e.recheck(&hash).await.unwrap(),
            "a pause" => {
                e.set_paused(&hash, true).await.unwrap();
                e.set_paused(&hash, false).await.unwrap();
            }
            "a.bin renamed" => {
                e.rename_path(&hash, vec!["a.bin".to_owned()], "z.bin".to_owned()).await.unwrap();
            }
            "moved" => {
                e.move_storage(&hash, other).await.unwrap();
                assert!(!b.saved(&seed, "hashed"), "at once, not when its files are looked at");
            }
            "moved and back" => {
                e.move_storage(&hash, other).await.unwrap();
                e.move_storage(&hash, home).await.unwrap();
            }
            "marked complete by hand" => {
                let batch = e.mark_complete(vec![hash], true).await.unwrap();
                assert_eq!(batch.done.len(), 1, "{batch:?}");
            }
            "removed and brought back" => {
                e.remove_many(vec![hash.clone()], false, true).await.unwrap();
                assert!(!b.saved(&seed, "hashed"), "{what}");
                let batch = e.bring_back(vec![hash]).await.unwrap();
                assert_eq!(batch.done.len(), 1, "{batch:?}");
            }
            "a copy in another folder" => {
                for (rel, _) in &made {
                    let to = other.join(rel);
                    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                    std::fs::copy(seed.folder.join(rel), to).unwrap();
                }
                age(&other);
                e.use_folder(&hash, other).await.unwrap();
            }
            _ => {}
        }
        b.until(what, || b.is_live(&seed)).await;
        b.restart(&seed).await;
        // A failed hash takes the rest with it: what is to count still is asked first.
        for (index, hashed) in [(2, hashed[1]), (0, hashed[0])] {
            assert_eq!(b.counts_as_hashed(&seed, index).await, hashed, "{what}: file {index}");
        }
        b.stop().await;
    }
}

/// A download with the ending of unfinished files and the Mark-of-the-Web: each piece was hashed when
/// it came, and neither the new name nor the mark takes that back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_finished_download_counts_as_hashed_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(dir.path(), 1).await;
    b.sh().store.lock().settings.behaviour.verify_on_upload = true;
    let made = files(0);
    let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
    let peer = b.seeder(&seed, &made).await;
    b.attach(&seed, vec![peer]).await;
    b.until("it is finished", || b.row(&seed).finished).await;
    b.named(&seed, &["a.bin", "b/b.bin", "c.bin"]).await;
    b.sh().run_motw();
    // Linux marks no file.
    #[cfg(not(target_os = "linux"))]
    {
        let marked = |rel: &str| {
            crate::behaviour::read_zone_identifier(&seed.folder.join(rel)).is_some()
        };
        b.until("the files are marked", || made.iter().all(|(rel, _)| marked(rel))).await;
    }
    b.restart(&seed).await;
    assert_eq!(u64::from(b.handle(&seed).unverified_pieces()), PIECES);
    for index in 0..3 {
        assert!(b.counts_as_hashed(&seed, index).await, "file {index}");
    }
    b.stop().await;
}

/// A file that is longer than the torrent says keeps what is after its end, so it is as long at the next start:
/// the saved map is taken on trust all the same, each piece hashed before its upload. One cut short is read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_longer_file_is_no_reason_to_read_everything() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(dir.path(), 1).await;
    b.sh().store.lock().settings.behaviour.verify_on_upload = true;
    let made = files(700);
    let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
    for (rel, data) in &made {
        put_file(&b.engine, &seed, rel, data);
    }
    let longer = [&made[2].1[..], &[9; 4321]].concat();
    put_file(&b.engine, &seed, "c.bin", &longer);
    b.attach(&seed, Vec::new()).await;
    b.until("it is checked", || b.is_live(&seed)).await;
    for _ in 0..2 {
        b.restart(&seed).await;
        assert_eq!(u64::from(b.handle(&seed).unverified_pieces()), PIECES, "taken on trust");
        assert!(std::fs::read(seed.folder.join("c.bin")).unwrap() == longer);
    }
    b.stop().await;
}
