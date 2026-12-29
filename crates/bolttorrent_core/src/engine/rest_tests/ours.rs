//! Issue #109: a download removed before it is complete takes its files along when it is asked to,
//! and its row says whether that may be asked for by itself (`TorrentRow::ours_to_bin`).

use super::*;
use crate::{
    AddOptions, AddRequest,
    adding::{RemoveMode, TEST_BINS},
    engine::drop_files::tests::tree,
};

/// a.bin in the pieces 0 to 40, b.bin in 40 to 48, c.bin in 48 to 80: both ends of b are in pieces of
/// the others.
fn big(salt: u64) -> Files {
    vec![
        ("a.bin", noise(salt + 1, 40 * PIECE + 5000)),
        ("b.bin", noise(salt + 2, 8 * PIECE)),
        ("c.bin", noise(salt + 3, 32 * PIECE)),
    ]
}

/// A file that lies in the download's folder before it is added.
type There<'a> = Option<(&'a str, &'a [u8])>;

/// The download as the window adds it, b left out, and a peer that has all of it and is slow.
async fn added(b: &mut Bench, salt: u64, there: There<'_>) -> Seed {
    let made = big(salt);
    let of = listed_real(&b.engine, &b.root, "Film", &made, 1).await;
    let peer = b.seeder(&of, &made).await;
    b.seeders.last().unwrap().ratelimits.set_upload_bps(std::num::NonZeroU32::new(200_000));
    let sh = b.sh().clone();
    sh.store.lock().seeds.clear();
    sh.metadata.lock().clear();
    let home = b.root.join("dl").join("Film");
    std::fs::create_dir_all(&home).unwrap();
    if let Some((rel, data)) = there {
        std::fs::write(home.join(rel), data).unwrap();
    }
    let request = AddRequest {
        source: Source::File(of.torrent_file.clone()),
        kind: Kind::Intake,
        folder: b.root.join("dl"),
        only_files: Some(vec![0, 2]),
        start_paused: false,
        ratio_limit: None,
        opts: AddOptions::default(),
    };
    let hash = b.engine.add_request(request).await.unwrap();
    let seed = sh.seed(&hash).unwrap();
    // Its first check is over, or two sessions' handles write one bitfield.
    b.until("it runs", || b.row(&seed).state == SeedState::Downloading).await;
    b.meet(&seed, peer).await;
    seed
}

/// Between a tenth and a third of it is here.
async fn begun(b: &Bench, seed: &Seed) {
    b.until("a tenth of it", || b.row(seed).progress_bytes > 8 * P).await;
    let row = b.row(seed);
    assert!(!row.finished && row.progress_bytes < 27 * P, "{}", row.progress_bytes);
}

/// The Recycle Bin of the test, or none, for all of the download's folder.
fn bin(b: &Bench, mode: RemoveMode, has: bool) -> PathBuf {
    b.sh().store.lock().settings.adding.remove_mode = mode;
    let bin = b.root.join("bin");
    TEST_BINS.lock().push((b.root.join("dl"), has.then(|| bin.clone())));
    bin
}

fn no_bins(b: &Bench) {
    TEST_BINS.lock().retain(|(root, _)| !root.starts_with(&b.root));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unfinished_download_goes_with_its_files() {
    for (salt, mode) in [(1100, RemoveMode::RecycleBin), (1200, RemoveMode::Delete)] {
        let dir = tempfile::tempdir().unwrap();
        let mut b = Bench::new(dir.path(), 1).await;
        let bin = bin(&b, mode, true);
        let seed = added(&mut b, salt, None).await;
        begun(&b, &seed).await;
        let there = tree(&b.root.join("dl"));
        assert!(there.contains(&"Film/a.bin.!qB".to_owned()), "{there:?}");
        match mode {
            RemoveMode::RecycleBin => b.until("the bin has answered", || b.row(&seed).ours_to_bin).await,
            RemoveMode::Delete => {
                b.tick().await;
                assert!(!b.row(&seed).ours_to_bin, "never for good");
            }
        }
        b.engine.remove(&seed.info_hash, true).await.unwrap();
        no_bins(&b);
        // The parts of the file left out are no file of anybody's: they go for good, in a moment.
        let there: Vec<String> = there.into_iter().filter(|p| p.starts_with("Film")).collect();
        b.until("nothing is left", || tree(&b.root.join("dl")).is_empty()).await;
        let gone = tree(&bin);
        match mode {
            RemoveMode::RecycleBin => assert_eq!(gone, there),
            RemoveMode::Delete => assert!(gone.is_empty(), "{gone:?}"),
        }
        b.stop().await;
    }
}

/// Somebody's own files are never offered for the bin by themselves: one that was there before, also
/// where the torrent leaves it out and has nothing of it, or a drive without a bin.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_there_before_is_not_ours() {
    let whole = big(1300);
    let part = &whole[0].1[..12 * PIECE];
    let cases: [(&str, u64, There, bool); 4] = [
        ("nothing was there", 1310, None, true),
        ("a part of it", 1300, Some(("a.bin", part)), true),
        ("another b, which is left out", 1320, Some(("b.bin", b"mine")), true),
        ("no bin", 1330, None, false),
    ];
    for (what, salt, there, has) in cases {
        let dir = tempfile::tempdir().unwrap();
        let mut b = Bench::new(dir.path(), 1).await;
        bin(&b, RemoveMode::RecycleBin, has);
        let seed = added(&mut b, salt, there).await;
        begun(&b, &seed).await;
        let ours = there.is_none();
        assert_eq!(b.sh().seed(&seed.info_hash).unwrap().only_ours, ours, "{what}");
        if ours && has {
            b.until(what, || b.row(&seed).ours_to_bin).await;
            // More on the disk than came through here: somebody put it there since.
            b.sh().store.lock().find_mut(&seed.info_hash).unwrap().downloaded_total = 0;
            assert!(!b.row(&seed).ours_to_bin, "{what}: too much is there");
        } else {
            for _ in 0..10 {
                b.tick().await;
                assert!(!b.row(&seed).ours_to_bin, "{what}");
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
        no_bins(&b);
        b.stop().await;
    }
}

/// Complete once, it is somebody's film: more files chosen later do not make it leftovers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_complete_is_not_offered_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(dir.path(), 1).await;
    bin(&b, RemoveMode::RecycleBin, true);
    let seed = added(&mut b, 1400, None).await;
    b.until("the bin has answered", || b.row(&seed).ours_to_bin).await;
    b.seeders[0].ratelimits.set_upload_bps(None);
    b.until("complete", || b.row(&seed).finished_unix.is_some()).await;
    assert!(!b.row(&seed).ours_to_bin);
    b.seeders[0].ratelimits.set_upload_bps(std::num::NonZeroU32::new(1));
    b.engine.set_only_files(&seed.info_hash, vec![0, 1, 2]).await.unwrap();
    b.until("it downloads b", || !b.row(&seed).finished).await;
    assert!(!b.row(&seed).ours_to_bin);
    no_bins(&b);
    b.stop().await;
}
