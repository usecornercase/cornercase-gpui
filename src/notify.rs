mod alert;
mod center;
mod feed;
mod telling;
pub(crate) mod update;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gpui::{
    AnyElement, AnyView, App, AppContext as _, ClickEvent, ClipboardItem, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    div, px,
};

use crate::cli::{self, Stream, Version};
use crate::desktop;
use crate::model::Session;
use crate::platform::Os;
use crate::store::{self, Busy, Store, ToastGo, ToastKind, args};
use crate::theme::{UI_FAMILY, colours, radius};
use crate::ui::{self, glass};
use update::UpdateToast;
use update::outcome::{self, CameBack, Here, Where};

pub(crate) use center::{Posted, listen};
use feed::Message;
pub(crate) use feed::{AppState, Event, Notes, Notice, Prefs, parse_event};
use telling::{Telling, Waiting};

const FLASH: Duration = Duration::from_millis(160);
const BELL_TOAST_EVERY: Duration = Duration::from_secs(30);
const SOUND_EVERY: Duration = Duration::from_secs(1);
const RETRY: Duration = Duration::from_secs(3);
const DISK_EVERY: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum InstallState {
    Idle,
    Running,
    Done(String),
    Manual(cli::ByHand),
    Failed(String),
}

pub(crate) struct FlowConsent {
    pub boot: String,
    pub workspace: u64,
    pub panes: Vec<u64>,
}

impl gpui::EventEmitter<FlowConsent> for Notifier {}

pub(crate) struct Notifier {
    store: Entity<Store>,
    events: Option<Stream>,
    generation: u64,
    boot: Option<String>,
    told_failure: bool,
    pub app: AppState,
    app_key: Option<(Option<String>, u64)>,
    active: bool,
    last_sound: Option<Instant>,
    told: HashSet<&'static str>,
    held: Vec<(&'static str, String)>,
    bell_toasts: HashMap<u64, Instant>,
    flash: u64,
    flashing: bool,
    pub install: InstallState,
    restart: Option<Stream>,
    disk: OnDisk,
    waits: Option<String>,
    expected: Option<outcome::Expected>,
    later: Vec<UpdateToast>,
    until_seen: Waiting,
}

#[derive(Default)]
struct OnDisk {
    version: Option<Version>,
    reading: bool,
}

impl Notifier {
    pub(crate) fn new(store: Entity<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&store, |this, _, cx| this.store_changed(cx)).detach();
        Self::follow_window(window, cx);
        Self::follow_updater(cx);
        Self {
            store,
            events: None,
            generation: 0,
            boot: None,
            told_failure: false,
            app: AppState::default(),
            app_key: None,
            active: window.is_window_active(),
            last_sound: None,
            told: HashSet::new(),
            held: Vec::new(),
            bell_toasts: HashMap::new(),
            flash: 0,
            flashing: false,
            install: InstallState::Idle,
            restart: None,
            disk: OnDisk::default(),
            waits: None,
            expected: None,
            later: Vec::new(),
            until_seen: Waiting::default(),
        }
    }

    fn follow_window(window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_window_activation(window, |this, window, cx| {
            this.active = window.is_window_active();
            let active = this.active;
            this.store.update(cx, |s, cx| s.bots_window_active(active, cx));
            if this.active {
                this.read_disk(cx);
                this.tell_held(cx);
                this.tell_later(cx);
                this.tell_until_seen(cx);
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            while this.update(cx, Self::read_disk).is_ok() {
                cx.background_executor().timer(DISK_EVERY).await;
            }
        })
        .detach();
    }

    fn follow_updater(cx: &mut Context<Self>) {
        if let Some(updater) = crate::self_update::entity(cx) {
            cx.observe(&updater, |this, _, cx| this.hear_updater(cx)).detach();
        }
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, Self::hear_updater);
        })
        .detach();
    }

    fn hear_updater(&mut self, cx: &mut Context<Self>) {
        for toast in crate::self_update::take_toasts(cx) {
            self.tell(toast, cx);
        }
    }

    fn tell(&mut self, toast: UpdateToast, cx: &mut Context<Self>) {
        let Some(toast) = hold_or_tell(self.active, toast, &mut self.later) else { return };
        let button = toast.details.map(|updating| ("Details".to_string(), ToastGo::Update(updating)));
        self.store.update(cx, |s, cx| s.toast_with(toast.text, toast.kind, button, cx));
    }

    fn tell_later(&mut self, cx: &mut Context<Self>) {
        for toast in std::mem::take(&mut self.later) {
            self.tell(toast, cx);
        }
    }

    fn store_changed(&mut self, cx: &mut Context<Self>) {
        let s = self.store.read(cx);
        let boot = s.session.as_ref().filter(|_| s.view_id.is_some()).map(|s| s.boot.clone());
        let app_key = s.app.as_ref().map(|v| {
            let boot = v.get("boot").and_then(|b| b.as_str()).map(str::to_string);
            (boot, v.get("revision").and_then(serde_json::Value::as_u64).unwrap_or(0))
        });
        let app = (app_key != self.app_key).then(|| s.app.as_ref().map(AppState::from_value).unwrap_or_default());

        if let Some(app) = app {
            self.app = app;
            self.app_key = app_key;
            self.read_disk(cx);
            self.check_came_back(cx);
            cx.notify();
        }
        if boot.is_some() && boot != self.boot {
            if self.boot.is_some() {
                self.install = InstallState::Idle;
                self.waits = None;
                self.restart = None;
                self.bell_toasts.clear();
                self.until_seen.forget();
                self.store.update(cx, |s, _| s.posted = Posted::default());
            }
            self.boot = boot;
            self.follow(cx);
        }
        self.tell_bots(cx);
    }

    fn tell_bots(&mut self, cx: &mut Context<Self>) {
        let told = self.store.update(cx, |s, _| s.take_told());
        for told in &told {
            self.announce(Telling::of_bot(told), cx);
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        self.events = None;
        self.events = store::follow_until(
            cx,
            args(&["events", "--notices", "--host", "--json"]),
            move |this, line, cx| {
                if generation == this.generation {
                    this.on_line(&line, cx);
                }
            },
            move |this, err, cx| this.ended(generation, &err, cx),
        );
        self.store.update(cx, Store::bot_stream_started);
    }

    fn ended(&mut self, generation: u64, err: &str, cx: &mut Context<Self>) {
        if generation != self.generation {
            return;
        }
        self.events = None;
        let err = last_line(err);
        if !err.is_empty() && !self.told_failure {
            self.told_failure = true;
            self.store.update(cx, |s, cx| s.toast(format!("Agent notices stopped: {err}"), ToastKind::Error, cx));
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RETRY).await;
            let _ = this.update(cx, |this, cx| this.retry(generation, cx));
        })
        .detach();
    }

    fn retry(&mut self, generation: u64, cx: &mut Context<Self>) {
        let connected = self.store.read(cx).view_id.is_some();
        if self.generation == generation && self.events.is_none() && connected {
            self.follow(cx);
        }
    }

    fn on_line(&mut self, line: &str, cx: &mut Context<Self>) {
        match parse_event(line) {
            Some(Event::Notice(notice)) => self.notice(&notice, cx),
            Some(Event::Clipboard { text, pane }) => self.clipboard(text, pane, cx),
            Some(Event::Bell { tab, pane, .. }) => self.bell(tab, pane, cx),
            Some(Event::Message(message)) => self.message(&message, cx),
            Some(Event::Bot(event)) => self.store.update(cx, |s, cx| s.bot_heard_here(&event, cx)),
            Some(Event::Other) | None => {}
        }
    }

    fn notice(&mut self, notice: &Notice, cx: &mut Context<Self>) {
        let store = self.store.read(cx);
        let there = notice.there(store.session.as_ref().map_or(&[], |session| &session.machines));
        if self.active && there.as_ref().is_some_and(|there| store.shows_notice(there)) {
            return;
        }
        self.announce(Telling::of_notice(notice, there), cx);
    }

    fn message(&mut self, message: &Message, cx: &mut Context<Self>) {
        if message.kind == "flow-consent"
            && let (Some(boot), Some(workspace)) = (self.boot.clone(), message.workspace)
        {
            cx.emit(FlowConsent { boot, workspace, panes: message.panes.clone() });
        }
        let store = self.store.read(cx);
        let looking = telling::Looking::of(self.active, store.sheet, store.routines_of().is_some());
        if telling::dropped(message, &looking, |key| store.busy(key)) {
            return;
        }
        let telling = Telling::of_message(message, store.session.as_ref());
        self.announce(telling, cx);
    }

    fn announce(&mut self, telling: Telling, cx: &mut Context<Self>) {
        let Some(telling) = self.until_seen.hold_or_pass(telling, self.active) else { return };
        let (text, button) = (telling.text.clone(), telling.button.clone());
        self.store.update(cx, |s, cx| s.toast_with(text, telling.kind, button, cx));
        let behind = !self.active;
        if !telling.needs_config(behind) {
            return;
        }
        store::run_json(cx, args(&["config", "--json"]), move |this, config, cx| {
            let prefs = config.map(|c| Prefs::from_config(&c)).unwrap_or_default();
            if let Some(cue) = &telling.sound
                && this.last_sound.is_none_or(|t| t.elapsed() >= SOUND_EVERY)
            {
                this.last_sound = Some(Instant::now());
                this.play(&prefs, cue, cx);
            }
            if telling.posts(behind, prefs.desktop) {
                this.notify_desktop(&telling, cx);
            }
        });
    }

    fn tell_until_seen(&mut self, cx: &mut Context<Self>) {
        for telling in self.until_seen.release(self.active) {
            self.announce(telling, cx);
        }
    }

    fn notify_desktop(&mut self, telling: &Telling, cx: &mut Context<Self>) {
        let Some(headline) = &telling.headline else { return };
        let go = telling.button.as_ref().map(|(_, go)| go.clone());
        let id = center::available().then(|| self.store.update(cx, |s, _| s.posted.remember(go)));
        let helper = alert::notification(Os::CURRENT, id, (headline, telling.banner_body()), &desktop::on_path);
        self.run_or_tell(helper.map(|helper| vec![helper]), alert::NOTIFICATION_FAILED, cx);
    }

    fn play(&mut self, prefs: &Prefs, cue: &str, cx: &mut Context<Self>) {
        let os = Os::CURRENT;
        let home = desktop::home_text();
        let own = prefs.own_sound(os, cue, &home).map(PathBuf::from);
        let file = alert::cue_sound(os, cue, own, &desktop::system_data_dirs());
        let tries = file.ok_or(alert::no_system_sound(os)).and_then(|file| alert::sound(os, &file, &desktop::on_path));
        self.run_or_tell(tries, alert::SOUND_FAILED, cx);
    }

    fn run_or_tell(
        &mut self,
        tries: Result<Vec<alert::Helper>, &'static str>,
        failed: &'static str,
        cx: &mut Context<Self>,
    ) {
        match tries {
            Ok(tries) => run_helper(tries, failed, cx),
            Err(why) => self.tell_once(why, why.to_string(), ToastKind::Info, cx),
        }
    }

    fn tell_once(&mut self, key: &'static str, text: String, kind: ToastKind, cx: &mut Context<Self>) {
        if self.told.insert(key) {
            self.store.update(cx, |s, cx| s.toast(text, kind, cx));
        }
    }

    fn tell_failure(&mut self, key: &'static str, text: String, cx: &mut Context<Self>) {
        if self.active {
            self.tell_once(key, text, ToastKind::Error, cx);
        } else {
            hold(&mut self.held, &self.told, key, text);
        }
    }

    fn tell_held(&mut self, cx: &mut Context<Self>) {
        for (key, text) in std::mem::take(&mut self.held) {
            self.tell_once(key, text, ToastKind::Error, cx);
        }
    }

    fn clipboard(&mut self, text: String, pane: Option<u64>, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        let program = pane.and_then(|id| {
            let session = self.store.read(cx).session.as_ref()?;
            let p = session.pane(id)?;
            p.agent.clone().or_else(|| p.program.clone())
        });
        let text = match program {
            Some(program) => format!("{program} copied to the clipboard"),
            None => "A program copied to the clipboard".to_string(),
        };
        self.store.update(cx, |s, cx| s.toast(text, ToastKind::Info, cx));
    }

    fn bell(&mut self, tab: Option<u64>, pane: Option<u64>, cx: &mut Context<Self>) {
        let store = self.store.read(cx);
        let session = store.session.as_ref();
        let shown = session.and_then(|s| s.shown().tab).filter(|_| store.shows_local());
        if tab.is_some() && tab == shown {
            self.flash(cx);
            return;
        }
        let key = pane.or(tab).unwrap_or(0);
        if self.bell_toasts.get(&key).is_some_and(|t| t.elapsed() < BELL_TOAST_EVERY) {
            return;
        }
        self.bell_toasts.insert(key, Instant::now());
        let place = tab.and_then(|t| session.and_then(|s| tab_place(s, t)));
        let text = place.map_or_else(|| "Bell in another tab".to_string(), |p| format!("Bell in {p}"));
        let action = tab.map(|t| (telling::SHOW.to_string(), ToastGo::Run(args(&["focus", "--tab", &t.to_string()]))));
        self.store.update(cx, |s, cx| s.toast_with(text, ToastKind::Info, action, cx));
    }

    pub(crate) fn flash(&mut self, cx: &mut Context<Self>) {
        self.flash += 1;
        let flash = self.flash;
        self.flashing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FLASH).await;
            let _ = this.update(cx, |this, cx| this.end_flash(flash, cx));
        })
        .detach();
    }

    fn end_flash(&mut self, flash: u64, cx: &mut Context<Self>) {
        if self.flash == flash {
            self.flashing = false;
            cx.notify();
        }
    }

    pub(crate) fn flashing(&self) -> Option<u64> {
        self.flashing.then_some(self.flash)
    }

    pub(crate) fn install(&mut self, cx: &mut Context<Self>) {
        if self.install == InstallState::Running {
            return;
        }
        let release = self.app.release().map(|r| r.version.clone()).unwrap_or_default();
        let target = cli::target();
        let (gate, words) = update_words(self.store.read(cx).cli_release());
        let host = target.host().map(str::to_string);
        self.install = InstallState::Running;
        self.waits = None;
        cx.notify();
        let busy = Busy::new("update", format!("Installing cornercase {release}…"));
        store::run_local_busy(
            cx,
            busy,
            move || Ok(ask_update(&target, &words)),
            move |this, result, cx| {
                let (answer, here) = result.unwrap_or_else(|e| (Err(e), None));
                this.installed_by(&answer, here.as_ref(), (&release, gate, host.as_deref()), cx);
            },
        );
    }

    fn installed_by(
        &mut self,
        answer: &anyhow::Result<cli::Answer>,
        here: Option<&Here>,
        (release, gate, host): (&str, cli::UpdateGate, Option<&str>),
        cx: &mut Context<Self>,
    ) {
        let place = host.map_or(Where::Here(here), Where::There);
        let outcome = outcome::of(answer, release, &place);
        self.waits = outcome.waits(gate, Os::CURRENT);
        self.install = outcome.state();
        if let InstallState::Done(version) = &self.install {
            self.expect(version.clone());
        }
        if let Some(toast) = outcome.toast(release, &place) {
            self.tell(toast, cx);
        }
        cx.notify();
    }

    fn expect(&mut self, version: String) {
        self.expected = self.app.boot.clone().map(|boot| outcome::Expected { version, boot });
    }

    fn check_came_back(&mut self, cx: &mut Context<Self>) {
        let Some(back) = self.expected.as_ref().and_then(|expected| outcome::came_back(expected, &self.app)) else {
            return;
        };
        self.expected = None;
        if let Some(host) = cli::host() {
            self.tell(back.toast(&Where::There(&host)), cx);
        } else if matches!(back, CameBack::Now(_)) {
            self.tell(back.toast(&Where::Here(None)), cx);
        } else {
            let read = cx.background_spawn(async { binary_here() });
            cx.spawn(async move |this, cx| {
                let here = read.await;
                let _ = this.update(cx, |this, cx| this.tell(back.toast(&Where::Here(Some(&here))), cx));
            })
            .detach();
        }
    }

    pub(crate) fn waits(&self) -> Option<&str> {
        self.waits.as_deref()
    }

    pub(crate) fn installed_version(&self) -> Option<String> {
        update::installed(&self.install, self.app.update.as_ref(), self.disk.version)
    }

    fn read_disk(&mut self, cx: &mut Context<Self>) {
        let offered = self.app.update.as_ref().is_some_and(|u| u.release.is_some() && !u.installed);
        if !offered || cli::host().is_some() {
            self.disk.version = None;
            return;
        }
        if std::mem::replace(&mut self.disk.reading, true) {
            return;
        }
        let read = cx.background_spawn(async { cli::installed_version() });
        cx.spawn(async move |this, cx| {
            let version = read.await;
            let _ = this.update(cx, |this, cx| this.disk_read(version, cx));
        })
        .detach();
    }

    fn disk_read(&mut self, version: Option<Version>, cx: &mut Context<Self>) {
        self.disk.reading = false;
        if self.disk.version != version {
            self.disk.version = version;
            cx.notify();
        }
    }

    pub(crate) fn restart(&mut self, when_idle: bool, cx: &mut Context<Self>) {
        if let Some(version) = self.installed_version() {
            self.expect(version);
        }
        if !when_idle {
            let busy = Busy::new("restart", "Restarting the server…");
            self.store.update(cx, |s, cx| s.run_aside(busy, args(&["restart", "--yes"]), cx));
            return;
        }
        self.restart = store::follow_until(
            cx,
            args(&["restart", "--when-idle", "--yes"]),
            |_, _, _| {},
            |this, err, cx| {
                this.restart = None;
                let err = last_line(&err);
                if !err.is_empty() {
                    this.store.update(cx, |s, cx| s.toast(err, ToastKind::Error, cx));
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn cancel_restart(&mut self, cx: &mut Context<Self>) {
        self.restart = None;
        self.store.update(cx, |s, cx| s.toast("Restart cancelled", ToastKind::Info, cx));
        cx.notify();
    }

    pub(crate) fn status_items(&self, this: &Entity<Self>, cx: &App) -> Vec<AnyElement> {
        [self.update_item(this), crate::self_update::status_item(cx), self.away_item(), self.awake_item()]
            .into_iter()
            .flatten()
            .collect()
    }

    fn update_item(&self, this: &Entity<Self>) -> Option<AnyElement> {
        let state =
            update::Chip::of(self.restart.is_some(), self.installed_version(), self.app.release(), &self.install)?;
        let n = this.clone();
        let (id, lead, text) = match state {
            update::Chip::Pending => ("restart-pending", dot(Some(colours::working())), colours::working()),
            update::Chip::Restart(_) => ("restart", None, colours::accent()),
            update::Chip::Installing(_) => (
                "update",
                Some(ui::spinner("installing", 10., colours::accent()).into_any_element()),
                colours::accent(),
            ),
            update::Chip::Found(_) => ("update", None, colours::accent()),
        };
        let item = chip(id, state.label(), lead, text).tooltip(tip(state.tip()));
        let item = match state {
            update::Chip::Pending => item.on_click(move |_: &ClickEvent, _, cx| n.update(cx, Notifier::cancel_restart)),
            update::Chip::Restart(_) => {
                item.on_click(move |_: &ClickEvent, window, cx| update::show_restart(n.clone(), window, cx))
            }
            _ => item.on_click(move |_: &ClickEvent, window, cx| update::show_update(n.clone(), window, cx)),
        };
        Some(item.into_any_element())
    }

    fn away_item(&self) -> Option<AnyElement> {
        if !self.app.away_ready() {
            return None;
        }
        let on = self.app.away_on();
        let (light, text, hint, command) = if on.is_empty() {
            let ready: Vec<String> =
                self.app.away.iter().filter(|a| a.ready).map(|a| feed::platform_name(&a.platform)).collect();
            (
                None,
                colours::muted(),
                format!("Click to have agents message you on {}", ready.join(" and ")),
                args(&["away"]),
            )
        } else {
            let names: Vec<String> = on.iter().map(|p| feed::platform_name(p)).collect();
            (
                Some(colours::waiting()),
                colours::text(),
                format!("Agents message you on {} while you are away. Click to stop.", names.join(" and ")),
                args(&["away", "--off"]),
            )
        };
        Some(
            chip("away", "away", dot(light), text)
                .tooltip(tip(hint))
                .on_click(move |_: &ClickEvent, _, cx| {
                    let busy = Busy::new("away", "Changing away…");
                    Store::get(cx).update(cx, |s, cx| s.run_aside(busy, command.clone(), cx));
                })
                .into_any_element(),
        )
    }

    fn awake_item(&self) -> Option<AnyElement> {
        let awake = self.app.keep_awake.as_ref()?;
        if awake.held {
            let by = awake.by.as_deref().map(|b| format!(" by {b}")).unwrap_or_default();
            return Some(
                chip("awake", "awake", dot(Some(colours::done())), colours::muted())
                    .tooltip(tip(format!("The machine is kept awake{by} while agents work")))
                    .into_any_element(),
            );
        }
        let why = awake.unavailable.as_ref()?;
        Some(
            chip("awake", "awake ✗", None, colours::muted())
                .tooltip(tip(format!("Cannot keep the machine awake: {why}")))
                .into_any_element(),
        )
    }
}

fn update_words(here: Option<Version>) -> (cli::UpdateGate, Vec<String>) {
    let gate = cli::UpdateGate::Here(here);
    (gate, gate.args(vec!["update".to_string()]))
}

fn ask_update(target: &cli::Target, args: &[String]) -> (anyhow::Result<cli::Answer>, Option<Here>) {
    let answer = cli::answer_on(target, args);
    let verify = checks_disk(target, &cli::update_answer(&answer));
    (answer, verify.then(binary_here))
}

fn checks_disk(target: &cli::Target, answer: &cli::UpdateAnswer) -> bool {
    matches!(target, cli::Target::Local) && matches!(answer, cli::UpdateAnswer::Printed(cli::Said::Done(_)))
}

fn binary_here() -> Here {
    Here { path: ui::home_relative(&cli::binary_path().to_string_lossy()), version: cli::installed_version() }
}

fn hold_or_tell(active: bool, toast: UpdateToast, later: &mut Vec<UpdateToast>) -> Option<UpdateToast> {
    if active {
        return Some(toast);
    }
    later.push(toast);
    None
}

fn last_line(err: &str) -> String {
    err.trim().lines().last().unwrap_or_default().to_string()
}

pub(crate) fn window_title(session: &Session) -> String {
    let shown = session.shown();
    let tab =
        session.projects.iter().flat_map(|p| &p.workspaces).flat_map(|w| &w.tabs).find(|t| Some(t.id) == shown.tab);
    let Some(tab) = tab else { return "cornercase".into() };
    let pane =
        shown.pane.and_then(|id| tab.panes.iter().find(|p| p.id == id)).or_else(|| tab.panes.iter().find(|p| p.active));
    let title = pane.and_then(|p| p.title.as_deref()).map(str::trim).filter(|t| !t.is_empty());
    format!("{} — cornercase", title.unwrap_or(&tab.name))
}

fn tab_place(session: &Session, tab: u64) -> Option<String> {
    session.projects.iter().find_map(|p| {
        p.workspaces
            .iter()
            .find_map(|w| w.tabs.iter().find(|t| t.id == tab).map(|t| format!("{} › {} › {}", p.name, w.name, t.name)))
    })
}

fn dot(colour: Option<Rgba>) -> Option<AnyElement> {
    let colour = colour?;
    Some(div().size(px(6.)).rounded_full().bg(colour).shadow(glass::glow(colour, 0.8, 5.)).into_any_element())
}

pub(crate) fn chip(
    id: &'static str,
    label: impl Into<SharedString>,
    lead: Option<AnyElement>,
    text: Rgba,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .gap(px(5.))
        .px(px(7.))
        .py(px(1.))
        .rounded(px(radius::chip()))
        .text_color(text)
        .cursor_pointer()
        .hover(|s| s.bg(colours::hover()))
        .children(lead)
        .child(label.into())
}

pub(crate) fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        glass::popover()
            .max_w(px(320.))
            .px(px(9.))
            .py(px(6.))
            .text_size(px(11.))
            .text_color(colours::text())
            .font_family(UI_FAMILY)
            .child(self.0.clone())
    }
}

fn hold(held: &mut Vec<(&'static str, String)>, told: &HashSet<&'static str>, key: &'static str, text: String) {
    if !told.contains(key) && !held.iter().any(|(known, _)| *known == key) {
        held.push((key, text));
    }
}

fn run_helper(tries: Vec<alert::Helper>, failed: &'static str, cx: &mut Context<Notifier>) {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || tx.send(alert::first_that_works(&tries, alert::run)));
    cx.spawn(async move |this, cx| {
        if let Ok(Err(why)) = rx.await {
            let text = format!("{failed}: {why}");
            let _ = this.update(cx, |this, cx| this.tell_failure(failed, text, cx));
        }
    })
    .detach();
}

#[cfg(test)]
mod tests;
