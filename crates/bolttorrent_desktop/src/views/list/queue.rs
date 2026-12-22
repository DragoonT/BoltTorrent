//! The queue of downloads, as the lists show it and change it. Plain functions over torrents, for
//! both looks.

use crate::api::{Kind, Torrent};

/// Counts the places in the queue from the first unfinished download, 0, 1, 2…: that is what
/// `Backend::move_in_queue` takes. The engine tells ranks, and a finished download keeps its own:
/// with the first three done the others stood at 3, 4 and 5, and one step up from 5 asked for the
/// place 4 of three.
pub fn settle(torrents: &mut [Torrent]) {
    let mut queue: Vec<(u32, usize)> = torrents
        .iter()
        .enumerate()
        .filter(|(_, t)| t.kind == Kind::Intake && !t.finished)
        .filter_map(|(i, t)| Some((t.queue_pos?, i)))
        .collect();
    queue.sort_unstable();
    for (place, (_, i)) in queue.into_iter().enumerate() {
        torrents[i].queue_pos = Some(place as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{api::StateName, views::list::sort::tests::torrent};

    fn ranked(name: &str, rank: u32) -> Torrent {
        let mut t = torrent(name, Kind::Intake, StateName::Queued);
        t.queue_pos = Some(rank);
        t
    }

    #[test]
    fn finished_downloads_take_no_place() {
        let mut done = ranked("done", 0);
        done.finished = true;
        done.queue_pos = None;
        let seed = torrent("seed", Kind::Air, StateName::Seeding);
        // Two of one rank keep the order of the list, as the engine has it.
        let mut list = [ranked("c", 9), done, ranked("a", 4), seed, ranked("b", 7), ranked("d", 9)];
        settle(&mut list);
        let places: Vec<_> = list.iter().map(|t| t.queue_pos).collect();
        assert_eq!(places, [Some(2), None, Some(0), None, Some(1), Some(3)]);
    }
}
