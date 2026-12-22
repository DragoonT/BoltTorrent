//! What there is to say of a newer version now, once for every place that says it.

use crate::api::{UpdateFault, UpdateMode, UpdatePhase, UpdatePlace, UpdateView};

/// What needs the person before BoltTorrent can go on by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// It runs from the disk image, from Downloads, or from where macOS moved it to.
    Image { can_move: bool },
    /// It may not write where it stands.
    NoRight,
    /// The system did not let it change its files (a Mac's App Management).
    Refused,
    /// The installation did not go through as many times as it is tried.
    Failed,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Say {
    /// Nothing newer, or nothing known yet.
    #[default]
    Nothing,
    /// This version is out, and the person says what next.
    Out(String),
    /// It is on its way, so much of it (0 to 1) is here.
    Coming(String, f32),
    /// It is here: a restart puts it in.
    Ready(String),
    Trouble(Trouble, Option<String>),
}

/// `phase` is the view's own, or, while it looks again, the one before that
/// (`UpdateWatch::phase`): twice a day a version that is here would else be gone for a second.
pub fn say(v: &UpdateView, phase: &UpdatePhase, mode: UpdateMode) -> Say {
    let version = v.found.as_ref().map(|f| f.version.clone());
    if let UpdatePlace::Image { can_move } = v.place {
        return Say::Trouble(Trouble::Image { can_move }, version);
    }
    let Some(version) = version else {
        return Say::Nothing;
    };
    if v.place == UpdatePlace::NoRight {
        return Say::Trouble(Trouble::NoRight, Some(version));
    }
    match phase {
        UpdatePhase::Ready if v.fault == Some(UpdateFault::NotAllowed) => {
            Say::Trouble(Trouble::Refused, Some(version))
        }
        UpdatePhase::Ready if !v.alone => Say::Trouble(Trouble::Failed, Some(version)),
        UpdatePhase::Ready | UpdatePhase::Installing => Say::Ready(version),
        UpdatePhase::Downloading { .. } => Say::Coming(version, phase.share().unwrap_or(0.)),
        // By itself it begins in a moment; a download that broke off waits for the person or for
        // the next try.
        UpdatePhase::Found
            if mode == UpdateMode::Auto && v.fault.is_none() && v.installed() =>
        {
            Say::Coming(version, 0.)
        }
        UpdatePhase::Found => Say::Out(version),
        UpdatePhase::Idle | UpdatePhase::Checking | UpdatePhase::Fresh => Say::Nothing,
    }
}

impl Say {
    /// The newer version it tells of.
    pub fn version(&self) -> Option<&str> {
        match self {
            Say::Nothing => None,
            Say::Out(v) | Say::Coming(v, _) | Say::Ready(v) => Some(v),
            Say::Trouble(_, v) => v.as_deref(),
        }
    }
}
