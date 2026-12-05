use gpui::{
    ClickEvent, Context, Div, IntoElement, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
};

use super::{Browser, Status, chrome, notice, shell, shell_ui};
use crate::platform::Os;
use crate::store::Store;
use crate::theme::{FONT_FAMILY, colours, radius};
use crate::ui;

const TEXT_WIDTH: f32 = 420.;

pub(crate) fn chrome_missing(why: &str) -> bool {
    why.contains(chrome::NO_CHROME)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trouble {
    Download,
    Unusable,
}

#[derive(Clone, Copy)]
pub(crate) enum Starting<'a> {
    Plain,
    Waiting,
    Downloading(&'a str),
}

pub(crate) fn shell_trouble(why: &str) -> Option<(Trouble, &str)> {
    let (_, sentence) = why.split_once(&format!("{}, and ", chrome::NO_CHROME))?;
    let trouble = if shell::unusable_text(sentence) { Trouble::Unusable } else { Trouble::Download };
    Some((trouble, sentence)).filter(|(_, sentence)| sentence.starts_with("Chrome's headless shell"))
}

pub(crate) fn shown_fallback<'a>(fallback: Option<&'a str>, failed_switch: Option<&'a str>) -> Option<&'a str> {
    failed_switch.or(fallback)
}

pub(crate) fn everyday_note(name: &str, fallback: Option<&str>) -> String {
    let head = format!("While this panel runs {name}, {name} in the Dock or Spotlight opens no window.");
    let broken = fallback.is_some_and(shell::unusable_text);
    let tail = if broken {
        "CORNERCASE_GPUI_CHROME picks another."
    } else {
        "Chrome's headless shell leaves yours alone; CORNERCASE_GPUI_CHROME picks another."
    };
    match fallback {
        Some(why) => format!("{}. {head} {tail}", shell::failure(why)),
        None => format!("{head} {tail}"),
    }
}

pub(crate) fn install_hint(os: Os, trouble: Option<Trouble>) -> &'static str {
    match (os, trouble) {
        (Os::Windows, _) => {
            "The Browser panel draws a headless Chromium, and not even Microsoft Edge was found where Windows \
             installs it. Install Google Chrome, Microsoft Edge or Brave, or set this variable to one's .exe, then \
             start cornercase-gpui again:"
        }
        (Os::Mac, Some(Trouble::Download)) => {
            "The Browser panel draws a headless Chromium. Check the connection and press Try again. As a last resort \
             install Google Chrome, Chromium, Microsoft Edge or Brave (the panel then holds that browser's Dock icon \
             while it runs), or point this variable at one before starting cornercase-gpui:"
        }
        (Os::Mac, Some(Trouble::Unusable)) => {
            "The Browser panel draws a headless Chromium, and Chrome's headless shell cannot run on this Mac, usually \
             because its macOS is older than the current Chrome supports. Install Google Chrome, Chromium, Microsoft \
             Edge or Brave (the panel then holds that browser's Dock icon while it runs), or point this variable at \
             one before starting cornercase-gpui:"
        }
        (Os::Mac | Os::Linux, _) => {
            "The Browser panel draws a headless Chromium. Install Google Chrome, Chromium, Microsoft Edge or Brave, or \
             point this variable at one before starting cornercase-gpui:"
        }
    }
}

pub(crate) fn variable_hint(os: Os) -> &'static str {
    match os {
        Os::Windows => r#"setx CORNERCASE_GPUI_CHROME "C:\path\to\chrome.exe""#,
        Os::Mac | Os::Linux => "CORNERCASE_GPUI_CHROME=/path/to/chrome",
    }
}

fn explanation(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .max_w(px(TEXT_WIDTH))
        .text_center()
        .text_size(px(12.))
        .line_height(px(18.))
        .text_color(colours::muted())
        .child(text.into())
}

fn code(text: &'static str) -> Div {
    div()
        .px(px(8.))
        .py(px(3.))
        .rounded(px(radius::chip()))
        .bg(colours::panel())
        .border_1()
        .border_color(colours::border())
        .font_family(FONT_FAMILY)
        .text_size(px(11.))
        .text_color(colours::soft())
        .child(text)
}

impl Browser {
    pub(super) fn starting(state: Starting<'_>) -> impl IntoElement {
        let (line, extra) = match state {
            Starting::Plain => ("Connecting to a headless Chrome…", None),
            Starting::Waiting => ("Waiting for the browser to start…", None),
            Starting::Downloading(version) => (
                "Downloading Chrome's headless shell (about 100 MB, once)…",
                Some(explanation(format!("Chrome for Testing {version}"))),
            ),
        };
        notice("Starting the browser").child(ui::busy("browser-starting", line)).children(extra)
    }

    pub(super) fn everyday_line(&self, cx: &mut Context<Self>) -> Option<Div> {
        let Status::Ready(engine) = &self.status else { return None };
        let name = engine.everyday.as_deref()?;
        let fallback = shown_fallback(engine.fallback.as_deref(), self.unusable());
        let button = if fallback.is_some_and(shell::unusable_text) {
            None
        } else if Store::get(cx).read(cx).busy(shell_ui::JOB) {
            Some(ui::busy_button("browser-use-shell", "Switching…", ui::Tone::Plain))
        } else {
            Some(
                ui::button("browser-use-shell", "Use Chrome's headless shell")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.use_shell(cx))),
            )
        };
        let note = everyday_note(name, fallback);
        let callout = ui::callout(colours::waiting(), format!("This panel runs {name}"), note).max_w(px(TEXT_WIDTH));
        Some(div().flex().flex_col().items_center().gap(px(8.)).child(callout).children(button))
    }

    pub(super) fn failed(why: &str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let retry = ui::button("browser-retry", "Try again").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.attempts = 0;
            chrome::retry_download();
            this.status = Status::Failed(String::new());
            this.restart(cx);
        }));
        if chrome_missing(why) {
            let trouble = shell_trouble(why);
            return notice("No Chromium browser found")
                .children(trouble.map(|(_, said)| explanation(said.to_string()).text_color(colours::failed())))
                .child(explanation(install_hint(Os::CURRENT, trouble.map(|(kind, _)| kind))))
                .child(code(variable_hint(Os::CURRENT)))
                .child(retry);
        }
        notice("The browser cannot be shown").child(explanation(why.to_string())).child(retry)
    }
}

#[cfg(test)]
mod tests;
