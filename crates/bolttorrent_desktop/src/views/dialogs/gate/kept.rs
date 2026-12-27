//! What was chosen in the add dialog, kept while the disk is waited for (issue #113): when the engine refuses
//! the torrent after the dialog has gone, «Повторить» brings it back as it was.

use std::collections::BTreeSet;

use bolttorrent_core::names::FileNames;
use gpui_kit::Context;

use super::{GateView, one::One, opts};
use crate::api::{Preview, Source};

/// The choices of the dialog, and of the torrents in it.
#[derive(Clone)]
pub struct Kept {
    folder: String,
    by_hand: bool,
    air_folder: Option<String>,
    start_now: bool,
    ratio: Option<f32>,
    category: String,
    cat_by_hand: bool,
    adding: opts::Choice,
    pub(super) ones: Vec<KeptOne>,
}

/// What was chosen of one torrent.
#[derive(Clone)]
pub(super) struct KeptOne {
    pub(super) source: Source,
    /// Empty: its files were not known.
    hash: String,
    sel: BTreeSet<u32>,
    root_name: Option<String>,
    names: FileNames,
    /// Why it was not taken.
    pub(super) refused: Option<String>,
}

impl Kept {
    /// The dialog is about one of its torrents now. Air's wait for their turn behind others.
    pub(super) fn is_for<'a>(&self, mut sources: impl Iterator<Item = &'a Source>) -> bool {
        sources.any(|s| self.ones.iter().any(|one| one.source == *s))
    }

    /// The same dialog with these torrents.
    pub(super) fn with(&self, ones: Vec<KeptOne>) -> Kept {
        Kept { ones, ..self.clone() }
    }
}

impl KeptOne {
    fn of(one: &One) -> Option<Self> {
        Some(Self {
            source: one.source.clone()?,
            hash: one.preview.as_ref().map(|p| p.info_hash.clone()).unwrap_or_default(),
            sel: one.sel.clone(),
            root_name: one.root_name.clone(),
            names: one.names.given(),
            refused: None,
        })
    }

    /// Its files are read again: the ticks and the names are what they were.
    pub(super) fn give_back(self, one: &mut One, p: &Preview) {
        if self.hash != p.info_hash {
            return;
        }
        one.sel = self.sel;
        one.root_name = self.root_name;
        one.names.give(self.names);
        one.refused = self.refused;
    }
}

impl GateView {
    /// The dialog's choices, with those of these torrents.
    pub(super) fn kept<'a>(&self, ones: impl Iterator<Item = &'a One>) -> Kept {
        Kept {
            folder: self.folder.clone(),
            by_hand: self.by_hand,
            air_folder: self.air_folder.clone(),
            start_now: self.start_now,
            ratio: self.ratio,
            category: self.category.clone(),
            cat_by_hand: self.cat_by_hand,
            adding: self.adding.clone(),
            ones: ones.filter_map(KeptOne::of).collect(),
        }
    }

    /// The dialog is open for torrents that were refused. Opened anew it has all that was chosen in it; to one
    /// that is at work already only what was chosen of the torrents comes along.
    pub(super) fn take_kept(&mut self, kept: Kept, anew: bool, cx: &mut Context<Self>) {
        self.again.extend(kept.ones);
        if !anew {
            return;
        }
        self.folder = kept.folder;
        self.by_hand = kept.by_hand;
        self.air_folder = kept.air_folder;
        self.start_now = kept.start_now;
        self.ratio = kept.ratio;
        self.category = kept.category;
        self.cat_by_hand = kept.cat_by_hand;
        self.adding = kept.adding;
        self.look_at_folder(cx);
    }

    /// What was chosen of `source` before, once.
    pub(super) fn chosen_before(&mut self, source: &Source) -> Option<KeptOne> {
        let i = self.again.iter().position(|k| k.source == *source)?;
        Some(self.again.swap_remove(i))
    }
}
