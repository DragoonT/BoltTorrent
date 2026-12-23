//! How the Web UI's settings are read and saved.

use super::*;

impl SettingsView {
    /// Reads the Web UI's settings (when Access opens, and after a change).
    pub(in crate::views::settings) fn load_webui(&mut self, cx: &mut Context<Self>) {
        self.web.gen_ += 1;
        let gen_ = self.web.gen_;
        let call = self.model.read(cx).backend().webui();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| {
                if this.web.gen_ == gen_ {
                    match got {
                        Ok(v) => {
                            this.web.view = Some(v);
                            this.web.failed = false;
                        }
                        Err(_) => this.web.failed = this.web.view.is_none(),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(in crate::views::settings) fn save_web(
        &mut self,
        cx: &mut Context<Self>,
        password: Option<String>,
        edit: impl FnOnce(&mut WebUiSettings),
    ) {
        let Some(view) = &self.web.view else { return };
        let old = view.settings.clone();
        let mut next = old.clone();
        edit(&mut next);
        if next == old && password.is_none() {
            return;
        }
        if let Some(v) = self.web.view.as_mut() {
            v.settings = next.clone();
        }
        // Saves go one after another (the password is hashed first, which takes a moment: a
        // switch flipped meanwhile must not be overwritten by the older settings), and a
        // reading on its way would show the old value.
        self.web.gen_ += 1;
        let merge = |(_, old_pw): (WebUiSettings, Option<String>),
                     (new, new_pw): (WebUiSettings, Option<String>)| {
            (new, new_pw.or(old_pw))
        };
        let secret = password.is_some();
        if let Some(job) = self.web.turns.ask((next.clone(), password), merge) {
            self.send_web(job, cx);
        }
        self.web_saved(old, next, secret);
        cx.notify();
    }

    /// The Web UI's settings were saved over `old`: «Отменить» puts back what changed. A new
    /// password (`secret`, or the DynDNS one alone) has nothing to put back: no toast.
    fn web_saved(
        &mut self,
        old: WebUiSettings,
        new: WebUiSettings,
        secret: bool,
    ) {
        let mut probe = old.clone();
        probe.dyndns_password = new.dyndns_password.clone();
        if secret || probe == new {
            return;
        }
        let a = self.announce_later(Box::new(move |this: &mut Self, cx: &mut Context<Self>| {
            this.save_web(cx, None, move |s| *s = carry(s, &new, &old))
        }));
        self.web.turns.announce(a);
    }

    fn send_web(
        &mut self,
        (next, password): (WebUiSettings, Option<String>),
        cx: &mut Context<Self>,
    ) {
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_webui(next, password);
            m.act(
                L(
                    "Couldn't save the Web UI settings",
                    "Не удалось сохранить настройки веб-интерфейса",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let ok = task.await.is_some();
            let _ = this.update(cx, |this, cx| {
                let (next, said) = this.web.turns.done(ok);
                this.say(said, cx);
                match next {
                    Some(job) => this.send_web(job, cx),
                    None => this.load_webui(cx),
                }
            });
        })
        .detach();
    }
}
