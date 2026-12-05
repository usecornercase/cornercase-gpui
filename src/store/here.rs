use gpui::Context;

use super::{Store, ToastKind, args, run};
use crate::cli;
use crate::model::Session;
use crate::model::machines::{self, Here, HereTag};

impl Store {
    pub(crate) fn follow_here(&mut self, session: &Session, cx: &mut Context<Self>) {
        if !self.there.here.wanted(&session.boot, session.config.revision) {
            return;
        }
        let since = self.there.here.ask(&session.boot, session.config.revision);
        run(cx, args(&["machines", "--json"]), move |this: &mut Store, result, cx| {
            let here = result.and_then(|out| machines::parse_list(&out)).map(|list| list.here);
            this.here_heard(since, here, cx);
            if let Some(session) = this.session.clone() {
                this.follow_here(&session, cx);
            }
        });
    }

    fn here_heard(&mut self, since: u64, here: anyhow::Result<Here>, cx: &mut Context<Self>) {
        match here {
            Ok(here) => {
                let changed = self.there.here.heard(since, Some(here));
                if changed {
                    cx.notify();
                }
            }
            Err(e) => {
                self.there.here.heard(since, None);
                let text = format!("Could not read this computer's name: {}", cli::reason(&e));
                self.toast(text, ToastKind::Error, cx);
            }
        }
    }

    pub(crate) fn take_here(&mut self, here: Here, cx: &mut Context<Self>) {
        if self.there.here.take(here) {
            cx.notify();
        }
    }

    pub(crate) fn here_tag(&self) -> Option<HereTag> {
        self.there.here.tag(&self.machines)
    }
}
