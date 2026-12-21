//! What the page of a remote qBittorrent says: why something did not work and what to do about
//! it, the state of a torrent as word, icon and colour, and what an address tells of its safety.

use gpui_kit::Hsla;

use crate::{
    api::{CertTrouble, RemoteAuth, RemoteCert, RemoteFault, RemotePriority, RemoteStatus,
        RemoteTrackerState, RemoteWay},
    i18n::{L, Lang, lang},
    theme::Palette,
};

/// A fault in plain words: what happened, what to do, and the system's own words if there are any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub head: String,
    pub todo: String,
    pub detail: String,
}

impl Said {
    /// In one line, for a toast.
    pub fn line(&self) -> String {
        [&self.head, &self.todo]
            .into_iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// How the person can deal with `f`.
pub fn said(f: &RemoteFault, auth: RemoteAuth) -> Said {
    let s = |head: &str, todo: &str| Said {
        head: head.to_owned(),
        todo: todo.to_owned(),
        detail: String::new(),
    };
    let with = |head: &str, todo: &str, detail: &str| Said {
        detail: detail.trim().to_owned(),
        ..s(head, todo)
    };
    match f {
        RemoteFault::BadUrl => s(
            L("This is not a server address.", "Это не адрес сервера."),
            L(
                "It begins with http:// or https://, for example http://192.168.1.20:8080.",
                "Он начинается с http:// или https://, например http://192.168.1.20:8080.",
            ),
        ),
        RemoteFault::CredentialsInUrl => s(
            L(
                "There is a user name or a password in the address.",
                "В адресе записаны имя или пароль.",
            ),
            L("Type them in the boxes below.", "Впишите их в поля ниже."),
        ),
        RemoteFault::NoSecret if auth == RemoteAuth::Key => s(
            L("The API key is missing.", "Не хватает API-ключа."),
            L("Paste it and connect again.", "Вставьте его и подключитесь ещё раз."),
        ),
        RemoteFault::NoSecret => s(
            L("The server asks for a password.", "Сервер просит пароль."),
            L(
                "Type the user name and the password of its Web UI.",
                "Введите имя и пароль от его веб-интерфейса.",
            ),
        ),
        RemoteFault::SavedSecret => s(
            L(
                "The saved password can't be read on this computer.",
                "Сохранённый пароль не читается на этом компьютере.",
            ),
            L("Type it again.", "Введите его заново."),
        ),
        RemoteFault::SecretNotSaved => s(
            L(
                "Connected, but the password could not be encrypted, so it was not saved.",
                "Подключено, но зашифровать пароль не вышло, поэтому он не сохранён.",
            ),
            L("You will be asked for it next time.", "В следующий раз его придётся ввести снова."),
        ),
        RemoteFault::NotSaved(why) => with(
            L(
                "The list of servers could not be saved.",
                "Не удалось сохранить список серверов.",
            ),
            L(
                "Check that there is room on the disk.",
                "Проверьте, есть ли место на диске.",
            ),
            why,
        ),
        RemoteFault::Unreachable(why) => with(
            L("The server does not answer.", "Сервер не отвечает."),
            L(
                "Check the address and the port, that the computer is on, and that the Web UI is turned on in qBittorrent's settings there.",
                "Проверьте адрес и порт, включён ли тот компьютер и включён ли веб-интерфейс в настройках qBittorrent на нём.",
            ),
            why,
        ),
        RemoteFault::Timeout => s(
            L("The server did not answer in time.", "Сервер не ответил вовремя."),
            L(
                "Check the address or try again a little later.",
                "Проверьте адрес или попробуйте немного позже.",
            ),
        ),
        RemoteFault::Certificate(_) => s(
            L(
                "This computer cannot confirm the server's certificate.",
                "Этот компьютер не может подтвердить сертификат сервера.",
            ),
            L("The password was not sent.", "Пароль не отправлен."),
        ),
        RemoteFault::Handshake(why) => with(
            L("The secure connection failed.", "Защищённое соединение не установилось."),
            L(
                "Maybe there is no HTTPS on this port. Try the address with http://.",
                "Возможно, на этом порту нет HTTPS. Попробуйте адрес с http://.",
            ),
            why,
        ),
        RemoteFault::Redirected(to) => Said {
            head: match lang() {
                Lang::En => format!("The server sends you to another address: {to}"),
                Lang::Ru => format!("Сервер отправляет на другой адрес: {to}"),
            },
            todo: L(
                "The password was not sent there. If the address is yours, use it.",
                "Пароль туда не отправлен. Если это ваш адрес, возьмите его.",
            )
            .to_owned(),
            detail: String::new(),
        },
        RemoteFault::WrongLogin => s(
            L("Wrong user name or password.", "Неверное имя или пароль."),
            L(
                "After several wrong tries the server blocks this computer for a while.",
                "После нескольких неверных попыток сервер на время заблокирует этот компьютер.",
            ),
        ),
        RemoteFault::WrongKey => s(
            L("The server does not take this key.", "Сервер не принимает этот ключ."),
            L(
                "Copy it again from the Web UI settings there. Keys need qBittorrent 5.2 or later.",
                "Скопируйте его ещё раз из настроек веб-интерфейса. Ключи есть с qBittorrent 5.2.",
            ),
        ),
        RemoteFault::Banned => s(
            L(
                "The server blocked this computer after wrong passwords.",
                "Сервер заблокировал этот компьютер после неверных паролей.",
            ),
            L(
                "The block ends by itself, usually in an hour. Restarting qBittorrent there lifts it at once.",
                "Блокировка пройдёт сама, обычно через час. Перезапуск qBittorrent на сервере снимает её сразу.",
            ),
        ),
        RemoteFault::HostRefused => s(
            L("The server does not answer to this name.", "Сервер не откликается на это имя."),
            L(
                "Add the name to “Server domains” in the Web UI settings there, or connect by its IP address.",
                "Добавьте имя в «Домены сервера» в настройках веб-интерфейса или подключитесь по IP-адресу.",
            ),
        ),
        RemoteFault::ProxyLogin => s(
            L(
                "A proxy in front of the server asks for a password of its own.",
                "Прокси перед сервером просит свой пароль.",
            ),
            L(
                "BoltTorrent cannot sign in to it. Let this path through in the proxy, or connect to the server directly.",
                "BoltTorrent не умеет входить через него. Откройте этот путь в прокси или подключитесь к серверу напрямую.",
            ),
        ),
        RemoteFault::NotQbittorrent => s(
            L(
                "There is no qBittorrent at this address.",
                "По этому адресу нет qBittorrent.",
            ),
            L(
                "Check the port. If the Web UI stands behind a proxy, its path is needed too, like https://example.org/qbittorrent/.",
                "Проверьте порт. Если веб-интерфейс стоит за прокси, нужен и путь, например https://example.org/qbittorrent/.",
            ),
        ),
        RemoteFault::TooOld(v) => Said {
            head: if v.is_empty() {
                L("qBittorrent there is too old.", "Там слишком старый qBittorrent.").to_owned()
            } else {
                match lang() {
                    Lang::En => format!("qBittorrent {v} there is too old."),
                    Lang::Ru => format!("Там слишком старый qBittorrent: {v}."),
                }
            },
            todo: L("It has to be 4.1 or later.", "Нужна версия 4.1 или новее.").to_owned(),
            detail: String::new(),
        },
        RemoteFault::Unsupported => s(
            L(
                "This version of qBittorrent cannot do that.",
                "Эта версия qBittorrent так не умеет.",
            ),
            L("Update it on the server.", "Обновите его на сервере."),
        ),
        RemoteFault::Gone => s(
            L(
                "The torrent is not on the server any more.",
                "Этого торрента на сервере больше нет.",
            ),
            "",
        ),
        RemoteFault::NotConnected => s(
            L("The connection was closed.", "Соединение закрыто."),
            L("Connect again.", "Подключитесь ещё раз."),
        ),
        RemoteFault::Refused(status, words) => Said {
            head: match lang() {
                Lang::En => format!("The server refused the request (HTTP {status})."),
                Lang::Ru => format!("Сервер отклонил запрос (HTTP {status})."),
            },
            todo: String::new(),
            detail: words.trim().to_owned(),
        },
        RemoteFault::BadAnswer => s(
            L("The server's answer can't be read.", "Ответ сервера не разобрать."),
            L("Try again a little later.", "Попробуйте немного позже."),
        ),
        RemoteFault::TorrentFile(name) => s(
            &match lang() {
                Lang::En => format!("{name} is not a .torrent file, or it can't be read."),
                Lang::Ru => format!("{name} не читается: это не .torrent-файл, или он повреждён."),
            },
            "",
        ),
        RemoteFault::NothingAdded => s(
            L("The server added nothing.", "Сервер ничего не добавил."),
            L(
                "Maybe these torrents are there already, or a link is wrong.",
                "Возможно, эти торренты там уже есть или в ссылке ошибка.",
            ),
        ),
    }
}

/// What is wrong with a certificate.
pub fn cert_trouble(c: &RemoteCert) -> String {
    match &c.trouble {
        CertTrouble::Unknown => L(
            "It is not signed by an authority this computer knows. For a server at home that is common: qBittorrent and many NAS boxes make their own certificate.",
            "Его не подписал ни один известный этому компьютеру центр. Для домашнего сервера это обычное дело: qBittorrent и многие NAS делают сертификат сами.",
        )
        .to_owned(),
        CertTrouble::WrongName => L(
            "It was made for another name than the one in the address.",
            "Он выдан на другое имя, а не на то, что в адресе.",
        )
        .to_owned(),
        CertTrouble::Expired => L("It has expired.", "Его срок истёк.").to_owned(),
        CertTrouble::NotYetValid => L(
            "It is not valid yet. Check the clock on both computers.",
            "Он ещё не действует. Проверьте часы на обоих компьютерах.",
        )
        .to_owned(),
        CertTrouble::Revoked => L(
            "The authority that issued it has withdrawn it. Such a certificate can't be accepted.",
            "Центр, который его выдал, его отозвал. Такой сертификат принять нельзя.",
        )
        .to_owned(),
        CertTrouble::Other(why) => match lang() {
            Lang::En => format!("The check failed: {why}"),
            Lang::Ru => format!("Проверка не прошла: {why}"),
        },
    }
}

/// What to say about an address before a password goes there, and whether it is a warning. None
/// for https, for this computer, and while it is no address yet.
pub fn way_note(way: RemoteWay) -> Option<(bool, &'static str)> {
    match way {
        RemoteWay::Safe => None,
        RemoteWay::PlainLocal => Some((
            false,
            L(
                "Without https the password travels unprotected. In your own network that is common.",
                "Без https пароль идёт без защиты. В своей домашней сети это обычное дело.",
            ),
        )),
        RemoteWay::PlainInternet => Some((
            true,
            L(
                "This address is outside your network, and http sends the password unprotected: anyone on the way can read it. Use https if the server has it.",
                "Этот адрес вне вашей сети, а http передаёт пароль без защиты: его может прочитать любой по пути. Возьмите https, если он там есть.",
            ),
        )),
    }
}

/// How a state reads: its colour, icon and word.
pub struct Look {
    pub color: Hsla,
    pub icon: &'static str,
    pub word: &'static str,
    /// The solid icon: something is going on.
    pub solid: bool,
    /// The bar of a finished, stopped torrent is paler.
    pub dim: bool,
}

pub fn look(s: RemoteStatus, p: &Palette) -> Look {
    let l = |color, icon, word| Look { color, icon, word, solid: true, dim: false };
    let still = |color, icon, word| Look { solid: false, ..l(color, icon, word) };
    match s {
        RemoteStatus::Downloading => l(p.blue, "circle-arrow-down", L("Downloading", "Качается")),
        RemoteStatus::Stalled => {
            still(p.blue, "circle-arrow-down", L("No peers yet", "Ждёт пиров"))
        }
        RemoteStatus::Seeding => l(p.green, "circle-arrow-up", L("Seeding", "Раздаётся")),
        RemoteStatus::Stopped => still(p.gray, "circle-pause", L("Paused", "Пауза")),
        RemoteStatus::Completed => Look {
            dim: true,
            ..still(p.green, "circle-check", L("Completed", "Завершён"))
        },
        RemoteStatus::Queued => still(p.gray, "clock", L("Queued", "В очереди")),
        RemoteStatus::Checking => still(p.amber, "scan-search", L("Checking", "Проверка")),
        RemoteStatus::Metadata => still(p.blue, "hourglass", L("Reading link", "Читает ссылку")),
        RemoteStatus::Moving => still(p.amber, "folder-input", L("Moving", "Перенос")),
        RemoteStatus::Missing => still(p.red, "triangle-alert", L("Files missing", "Нет файлов")),
        RemoteStatus::Error => still(p.red, "triangle-alert", L("Error", "Ошибка")),
        RemoteStatus::Other => still(p.gray, "circle-question-mark", L("Unknown", "Неизвестно")),
    }
}

pub fn priority(p: RemotePriority) -> &'static str {
    match p {
        RemotePriority::Skip => L("Don't download", "Не качать"),
        RemotePriority::Normal => L("Normal", "Обычный"),
        RemotePriority::High => L("High", "Высокий"),
        RemotePriority::Max => L("Highest", "Наивысший"),
    }
}

/// A tracker's state and its colour.
pub fn tracker(s: RemoteTrackerState, p: &Palette) -> (&'static str, Hsla) {
    match s {
        RemoteTrackerState::Off => (L("Off", "Выключен"), p.gray),
        RemoteTrackerState::NotContacted => (L("Not asked yet", "Ещё не опрошен"), p.gray),
        RemoteTrackerState::Working => (L("Works", "Работает"), p.green),
        RemoteTrackerState::Updating => (L("Asking now", "Опрашивается"), p.amber),
        RemoteTrackerState::Failed => (L("Does not work", "Не работает"), p.red),
    }
}

/// How the server is reached from outside (`connection_status`).
pub fn connection(s: &str) -> Option<&'static str> {
    match s {
        "connected" => Some(L("Reachable from outside", "Доступен извне")),
        "firewalled" => Some(L("Port closed from outside", "Порт закрыт извне")),
        "disconnected" => Some(L("No network", "Нет сети")),
        _ => None,
    }
}

/// The host and path of a server's address, without the scheme: what tells one from another.
pub fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    rest.trim_end_matches('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_words_say_every_fault_in_both_languages() {
        let _g = crate::i18n::TEST_LOCK.lock();
        let cert = crate::api::demo::remote::demo_cert(false);
        let all = [
            RemoteFault::BadUrl,
            RemoteFault::CredentialsInUrl,
            RemoteFault::NoSecret,
            RemoteFault::SavedSecret,
            RemoteFault::SecretNotSaved,
            RemoteFault::NotSaved("disk full".into()),
            RemoteFault::Unreachable("refused".into()),
            RemoteFault::Timeout,
            RemoteFault::Certificate(Box::new(cert)),
            RemoteFault::Handshake(String::new()),
            RemoteFault::Redirected("https://x.example/".into()),
            RemoteFault::WrongLogin,
            RemoteFault::WrongKey,
            RemoteFault::Banned,
            RemoteFault::HostRefused,
            RemoteFault::ProxyLogin,
            RemoteFault::NotQbittorrent,
            RemoteFault::TooOld("v3.3.16".into()),
            RemoteFault::TooOld(String::new()),
            RemoteFault::Unsupported,
            RemoteFault::Gone,
            RemoteFault::NotConnected,
            RemoteFault::Refused(409, "conflict".into()),
            RemoteFault::BadAnswer,
            RemoteFault::TorrentFile("a.torrent".into()),
            RemoteFault::NothingAdded,
        ];
        let cyrillic = |s: &str| s.chars().any(|c| ('а'..='я').contains(&c));
        for auth in [RemoteAuth::Password, RemoteAuth::Key] {
            for f in &all {
                crate::i18n::set_lang(Lang::Ru);
                let ru = said(f, auth);
                assert!(cyrillic(&ru.head), "{f:?}: {ru:?}");
                assert!(ru.todo.is_empty() || cyrillic(&ru.todo), "{f:?}: {ru:?}");
                crate::i18n::set_lang(Lang::En);
                let en = said(f, auth);
                assert!(en.head.len() > 10 && !cyrillic(&en.line()), "{f:?}: {en:?}");
                assert_eq!(en.todo.is_empty(), ru.todo.is_empty(), "{f:?}");
            }
        }
    }

    #[test]
    fn remote_words_warn_about_http_only() {
        let _g = crate::i18n::TEST_LOCK.lock();
        assert_eq!(way_note(crate::api::remote_way("https://nas.example")), None);
        assert_eq!(way_note(crate::api::remote_way("http://127.0.0.1:8080")), None);
        let loud = |u: &str| way_note(crate::api::remote_way(u)).map(|n| n.0);
        assert_eq!(loud("http://192.168.1.20:8080"), Some(false));
        assert_eq!(loud("http://seedbox.example:8080"), Some(true));
        assert_eq!(host("https://seedbox.example/qbittorrent/"), "seedbox.example/qbittorrent");
    }
}
