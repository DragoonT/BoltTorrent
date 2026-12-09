//! The user's arrangement of the window: which panels show, where they dock and how big they
//! are, the order and widths of the table's columns, the order of Tablo's tiles. Saved in
//! `window.json` under `"layout"`; Settings → «Раскладка» and the panels themselves (drag,
//! resize, right-click) change it through `AppModel::set_layout`.
//!
//! Every field has a default, so an older or hand-edited file still loads.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_reads_as_the_default() {
        let l: Layout = serde_json::from_str(r#"{"no_such_key": 1}"#).unwrap();
        assert_eq!(l, Layout::default());
    }
}
