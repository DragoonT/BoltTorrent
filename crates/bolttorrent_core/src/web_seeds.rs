//! HTTP sources (BEP 19 web seeds) of an Intake torrent, as edited in the window.

use anyhow::bail;

/// The list as saved: each URL trimmed, http or https with a host, each once, in the order
/// given. Editing one address keeps the others (qBittorrent 5.3 lost them).
pub fn clean_list(urls: Vec<String>) -> anyhow::Result<Vec<String>> {
    let mut out: Vec<String> = Vec::with_capacity(urls.len());
    for raw in urls {
        let u = raw.trim();
        if u.is_empty() {
            continue;
        }
        let ok = url::Url::parse(u)
            .is_ok_and(|p| matches!(p.scheme(), "http" | "https") && p.has_host());
        if !ok {
            bail!("\"{u}\" is not a web seed address. Use an http:// or https:// URL");
        }
        if !out.iter().any(|x| x == u) {
            out.push(u.to_owned());
        }
    }
    Ok(out)
}

/// `list` with the URL at `index` replaced by `url` (or removed when `url` is empty); the
/// other addresses stay where they were.
pub fn edit(list: &[String], index: usize, url: &str) -> Vec<String> {
    let mut out = list.to_vec();
    if index < out.len() {
        if url.trim().is_empty() {
            out.remove(index);
        } else {
            out[index] = url.trim().to_owned();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_cleaned_and_kept_in_order() {
        let got = clean_list(vec![
            " https://a.example/files/ ".into(),
            String::new(),
            "http://b.example/x".into(),
            "https://a.example/files/".into(),
        ])
        .unwrap();
        assert_eq!(got, vec!["https://a.example/files/", "http://b.example/x"]);
        assert!(clean_list(vec!["ftp://c.example/".into()]).is_err());
        assert!(clean_list(vec!["not a url".into()]).is_err());
    }

    #[test]
    fn editing_one_keeps_the_others() {
        let list = vec![
            "http://a/".to_owned(),
            "http://b/".into(),
            "http://c/".into(),
        ];
        assert_eq!(
            edit(&list, 1, "http://bb/"),
            vec!["http://a/", "http://bb/", "http://c/"]
        );
        assert_eq!(edit(&list, 0, " "), vec!["http://b/", "http://c/"]);
        assert_eq!(edit(&list, 9, "http://x/"), list);
    }
}
