//! No torrent gets at the parts of others by the names it has (`disk::is_ours`).

use super::*;

/// The .torrent of a folder `root` with these files. Our own maker leaves such a folder out, so it is made under a
/// name as long, and written into it.
async fn hostile(at: &Path, root: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let plain = |name: &str| name.replacen(".b", "xb", 1).replacen(".B", "xB", 1);
    let source = at.join("hostile").join(plain(root));
    for (path, bytes) in files {
        let path = source.join(plain(path));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let options = librqbit::CreateTorrentOptions { piece_length: Some(16384), ..Default::default() };
    let made = librqbit::create_torrent(&source, options, &BlockingSpawner::new(2)).await.unwrap();
    let mut bytes = made.as_bytes().unwrap().to_vec();
    for at in 0..bytes.len() - 4 {
        if bytes[at] == b'x' && bytes[at + 1..at + 5].eq_ignore_ascii_case(b"bolt") {
            bytes[at] = b'.';
        }
    }
    let torrent = at.join(format!("{}.torrent", plain(root)));
    fs::write(&torrent, bytes).unwrap();
    fs::remove_dir_all(at.join("hostile")).unwrap();
    torrent
}

fn request(torrent: &Path, folder: PathBuf, layout: Option<crate::ContentLayout>) -> AddRequest {
    AddRequest {
        source: Source::File(torrent.to_owned()),
        kind: Kind::Intake,
        folder,
        only_files: None,
        start_paused: true,
        ratio_limit: None,
        opts: crate::adding::AddOptions { layout, ..Default::default() },
    }
}

fn paths(case: &Case, hash: &str) -> Vec<String> {
    case.w.engine().files(hash).unwrap().into_iter().map(|f| f.path.join("/")).collect()
}

/// By its own folder, by a folder in it or a file: it is beside the others' parts, and no name given later brings it there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_torrent_cannot_reach_the_parts_of_others() {
    let mut case = new_download().await;
    case.put_beside().await;
    let (root, dl) = (case.w.root().to_owned(), case.w.root().join("dl"));
    let theirs = format!("{}/1.part", case.w.hash);
    let evil = vec![9; HEAD + TAIL];
    let e = case.w.engine().clone();

    // Its root is the folder.
    let torrent = hostile(&root, ".BoltTorrent-Parts", &[(&theirs, &evil), ("a", b"a")]).await;
    let first = e.add_request(request(&torrent, dl.clone(), None)).await.unwrap();
    assert_eq!(case.sh().seed(&first).unwrap().folder, dl.join("_.BoltTorrent-Parts"));

    e.remove(&first, false).await.unwrap();

    // Its files go straight into the folder it is saved in.
    let inner = format!(".bolttorrent-parts/{theirs}");
    let torrent = hostile(&root, "Pack two", &[(&inner, &evil), (".bolttorrent/0-1.kept", b"k"), ("sub/.bolttorrent", b"f")]).await;
    let straight = Some(crate::ContentLayout::NoSubfolder);
    let second = e.add_request(request(&torrent, dl.clone(), straight)).await.unwrap();
    let mut given = paths(&case, &second);
    given.sort();
    assert_eq!(given, ["_.bolttorrent-parts/".to_owned() + &theirs, "_.bolttorrent/0-1.kept".into(), "sub/_.bolttorrent".into()]);

    // Their part is a file of the very length: "Use existing folder" does not take it for its own either.
    let shown = e.use_folder(&second, dl.clone()).await;
    assert!(shown.is_err() && case.sh().seed(&second).unwrap().renames.len() == 3);

    // By hand, all at once, and back to the names of the torrent.
    let path = |p: &str| p.split('/').map(str::to_owned).collect::<Vec<_>>();
    for name in [".bolttorrent-parts", ".BOLTTORRENT-PARTS", ".bolttorrent"] {
        let refused = e.rename_path(&second, path("_.bolttorrent-parts"), name.to_owned()).await.unwrap_err();
        assert!(format!("{refused:#}").contains("files of its own"), "{refused:#}");
        for index in 0..3 {
            assert!(e.rename_files(&second, BTreeMap::from([(index, name.to_owned())])).await.is_err());
        }
    }
    e.restore_names(&second).await.unwrap();
    let mut now = paths(&case, &second);
    now.sort();
    assert_eq!(now, given);
    // Another name of it does go back.
    e.rename_path(&second, path("sub"), "other".into()).await.unwrap();
    e.restore_names(&second).await.unwrap();
    assert!(paths(&case, &second).contains(&"sub/_.bolttorrent".to_owned()));

    // Saved in it, moved into it.
    let third = hostile(&root, "Third", &[("z", b"z")]).await;
    for into in [case.folder.clone(), dl.join(".BoltTorrent-Parts").join(&case.w.hash)] {
        assert!(e.add_request(request(&third, into.clone(), None)).await.is_err());
        let refused = e.move_storage(&second, into).await.unwrap_err();
        assert!(format!("{refused:#}").contains("files of its own"), "{refused:#}");
    }
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.whole().await;
    case.w.close().await;
}

/// The same for a folder the person chose for all parts: any torrent may be called as it is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nor_those_in_a_folder_of_ones_own() {
    let mut case = new_download().await;
    let dl = case.w.root().join("dl");
    case.folder = dl.join("Parts");
    case.turn_on(&case.folder).await;
    let file = format!("{}/1.part", case.w.hash);
    let torrent = hostile(case.w.root(), "Parts", &[(&file, &vec![9; HEAD + TAIL]), ("a", b"a")]).await;
    let refused = case.w.engine().add_request(request(&torrent, dl.clone(), None)).await.unwrap_err();
    assert!(format!("{refused:#}").contains("files of its own"), "{refused:#}");
    let elsewhere = case.w.root().join("dl").join("Two");
    let hash = case.w.engine().add_request(request(&torrent, elsewhere, None)).await.unwrap();
    assert!(case.w.engine().move_storage(&hash, dl).await.is_err());
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.whole().await;
    case.w.close().await;
}
