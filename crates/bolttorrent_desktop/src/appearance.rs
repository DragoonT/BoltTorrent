//! The user's appearance beyond the look and light/dark: the theme preset of each look, the
//! accent, fonts, sizes and density. Saved in `window.json` under `"appearance"`; Settings →
//! «Оформление» changes it through `AppModel::set_appearance`, and `theme::apply` builds the
//! palette from it.
//!
//! Every field has a default, so an older or hand-edited file still loads.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_reads_as_the_default() {
        let a: Appearance = serde_json::from_str(r#"{"no_such_key": 1}"#).unwrap();
        assert_eq!(a, Appearance::default());
    }
}
