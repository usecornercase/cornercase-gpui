use gpui::{Context, Entity};

use super::shell::{self, Release, Step};
use super::states::Starting;
use super::{Browser, Engine, chrome, say};
use crate::store::{Busy, Store};

pub(crate) const JOB: &str = "browser:shell";

#[derive(Default)]
pub(super) struct Upkeep {
    fetching: Fetch,
    checked: bool,
    told: bool,
    switching: bool,
    unusable: Option<String>,
}

#[derive(Default)]
enum Fetch {
    #[default]
    Idle,
    Waiting,
    Downloading(String, Entity<Store>, u64),
}

pub(crate) fn fallback_toast(why: &str, name: &str) -> String {
    let tail = if shell::unusable_text(why) {
        ""
    } else {
        " Close its tabs and use its start page to switch to the headless shell."
    };
    format!("{}. The Browser panel runs {name} for now.{tail}", shell::failure(why))
}

impl Browser {
    pub(super) fn shell_step(&mut self, step: &Step, cx: &mut Context<Self>) {
        let Step::Downloading(version) = step else {
            self.shell.fetching = Fetch::Waiting;
            return;
        };
        self.shell_fetched(cx);
        let busy = Busy::new(JOB, "Downloading Chrome's headless shell…");
        let store = Store::get(cx);
        let job = store.update(cx, |s, cx| s.start_job(busy, cx));
        self.shell.fetching = Fetch::Downloading(version.clone(), store, job);
    }

    pub(super) fn starting_state(&self) -> Starting<'_> {
        match &self.shell.fetching {
            Fetch::Downloading(version, ..) => Starting::Downloading(version),
            Fetch::Waiting => Starting::Waiting,
            Fetch::Idle => Starting::Plain,
        }
    }

    fn shell_fetched(&mut self, cx: &mut Context<Self>) {
        if let Fetch::Downloading(_, store, job) = std::mem::take(&mut self.shell.fetching) {
            store.update(cx, |s, cx| s.end_job(job, cx));
        }
    }

    pub(super) fn started(&mut self, engine: Engine, cx: &mut Context<Self>) {
        self.shell_fetched(cx);
        let refresh = engine.kept && !self.shell.checked;
        let told = engine.fallback.clone().zip(engine.everyday.clone()).filter(|_| !self.shell.told);
        self.ready(engine, cx);
        if let Some((why, name)) = told {
            self.shell.told = true;
            say(fallback_toast(&why, &name), cx);
        }
        if refresh {
            self.refresh_shell(cx);
        }
    }

    pub(super) fn failed_to_start(&mut self, why: String, cx: &mut Context<Self>) {
        self.shell_fetched(cx);
        self.status = super::Status::Failed(why);
    }

    fn refresh_shell(&mut self, cx: &mut Context<Self>) {
        self.shell.checked = true;
        let Some(platform) = shell::here() else { return };
        let root = shell::root(&chrome::profile());
        cx.spawn(async move |this, cx| {
            let looking = root.clone();
            let newer = cx.background_executor().spawn(async move { shell::newer(&looking, platform) }).await;
            let Ok(Some(release)) = newer else { return };
            let _ = this.update(cx, |_, cx| Self::update_shell(root, platform, release, cx));
        })
        .detach();
    }

    fn update_shell(root: std::path::PathBuf, platform: &'static str, release: Release, cx: &mut Context<Self>) {
        let busy = Busy::new(JOB, "Updating Chrome's headless shell…");
        let store = Store::get(cx);
        let job = store.update(cx, |s, cx| s.start_job(busy, cx));
        cx.spawn(async move |this, cx| {
            let done = cx.background_executor().spawn(async move { shell::install(&root, platform, &release) }).await;
            let failed = done.err().map(|e| format!("Chrome's headless shell could not be updated: {e:#}"));
            let _ = this.update(cx, |_, cx| Self::job_done(&store, job, failed, cx));
        })
        .detach();
    }

    fn job_done(store: &Entity<Store>, job: u64, failed: Option<String>, cx: &mut Context<Self>) {
        store.update(cx, |s, cx| s.end_job(job, cx));
        if let Some(why) = failed {
            say(why, cx);
        }
    }

    pub(super) fn unusable(&self) -> Option<&str> {
        self.shell.unusable.as_deref()
    }

    pub(super) fn switching(&mut self) -> bool {
        std::mem::take(&mut self.shell.switching)
    }

    pub(super) fn use_shell(&mut self, cx: &mut Context<Self>) {
        self.shell.switching = true;
        let busy = Busy::new(JOB, "Switching the Browser panel to Chrome's headless shell…");
        let store = Store::get(cx);
        let job = store.update(cx, |s, cx| s.start_job(busy, cx));
        cx.spawn(async move |this, cx| {
            let done = cx.background_executor().spawn(async { chrome::switch_to_shell() }).await;
            let failed = done.err().map(|e| format!("{e:#}"));
            let _ = this.update(cx, |this, cx| {
                this.shell.switching &= failed.is_none();
                this.shell.unusable = failed.clone().filter(|why| shell::unusable_text(why));
                Self::job_done(&store, job, failed, cx);
            });
        })
        .detach();
    }
}
