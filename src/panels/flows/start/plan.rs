use serde::Deserialize;

use crate::model::Spot;
use crate::model::accounts::pick::{AccountPick, account_args};
use crate::model::machines::run_on::issue::IssueThere;
use crate::panels::flows::model::project_args;
use crate::store::args;

const TOO_OLD: &str = "A task of your own on an issue needs cornercase 0.12.239 or newer.";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FlowStart {
    pub(crate) project: Option<u64>,
    pub(crate) projects: Option<Vec<u64>>,
    pub(crate) flow: Option<String>,
    pub(crate) issue: Option<IssueTask>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct IssueTask {
    pub(crate) key: String,
    pub(crate) source: String,
    pub(crate) title: String,
    pub(crate) branch: String,
    pub(crate) prompt: Option<String>,
}

impl IssueTask {
    pub(crate) fn workspace_name(&self) -> String {
        format!("{} {}", self.key, self.title)
    }

    pub(super) fn task(&self) -> String {
        self.prompt.as_deref().unwrap_or_default().trim_end().to_string()
    }

    pub(super) fn learn(&mut self, prompt: Option<String>) {
        self.prompt = prompt;
    }

    pub(super) fn there(&self, read: Option<&IssueThere>) -> Self {
        Self {
            prompt: read.map(IssueThere::task),
            branch: read.map(|read| read.branch().to_string()).unwrap_or_default(),
            ..self.clone()
        }
    }

    fn edited(&self, typed: &str) -> Option<String> {
        changed(typed, &self.task())
    }

    pub(super) fn read_args(&self, project: Option<u64>) -> Vec<String> {
        let mut command = args(&["issue", "read", &self.key, "--source", &self.source, "--json"]);
        command.extend(project_args(project));
        command
    }
}

pub(super) fn issue_note(machine: Option<&str>) -> String {
    let whose = machine.map_or_else(|| "settings'".to_string(), |machine| format!("{machine}'s"));
    format!("The task starts as the issue's, through {whose} prompt template.")
}

pub(super) fn issue_hints(machine: Option<&str>) -> (String, String) {
    match machine {
        Some(machine) => {
            (format!("The issue's, through {machine}'s prompt template"), format!("The issue's branch on {machine}"))
        }
        None => ("The issue's, through settings' prompt template".to_string(), "The issue's branch".to_string()),
    }
}

#[derive(Deserialize)]
struct ReadPrompt {
    #[serde(default)]
    prompt: String,
}

pub(super) fn issue_prompt(out: &str) -> anyhow::Result<Option<String>> {
    let read: ReadPrompt = serde_json::from_str(out.trim())?;
    Ok(filled(&read.prompt).map(|_| read.prompt))
}

impl FlowStart {
    pub(crate) fn in_project(project: Option<u64>) -> Self {
        Self { project, ..Self::default() }
    }

    pub(super) fn choices<T: Clone>(&self, open: &[(u64, T)]) -> Vec<(u64, T)> {
        let allowed = |id: &u64| self.projects.as_ref().is_none_or(|only| only.contains(id));
        open.iter().filter(|(id, _)| allowed(id)).cloned().collect()
    }

    pub(super) fn chosen<T>(&self, choices: &[(u64, T)], shown: Option<u64>) -> Option<u64> {
        let listed = |id: &u64| choices.iter().any(|(choice, _)| choice == id);
        let wanted = self.project.filter(listed);
        if self.projects.is_some() {
            return wanted;
        }
        wanted.or(shown.filter(listed)).or_else(|| choices.first().map(|(id, _)| *id))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Typed {
    pub prompt: String,
    pub issue: String,
    pub branch: String,
    pub workspace: String,
    pub focus: bool,
    pub close_when_merged: bool,
    pub free_builds: bool,
    pub accounts: Vec<AccountPick>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Task {
    Prompt(String),
    Issue { key: String, source: Option<String>, prompt: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Plan {
    pub flow: String,
    pub project: Option<u64>,
    pub task: Task,
    pub branch: Option<String>,
    pub workspace_name: Option<String>,
    pub focus: bool,
    pub close_when_merged: bool,
    pub free_builds: bool,
    pub accounts: Vec<AccountPick>,
}

pub(super) fn plan(flow: &str, project: Option<u64>, issue: Option<&IssueTask>, typed: &Typed) -> Result<Plan, String> {
    let (task, branch, workspace_name) = match issue {
        Some(_) if project.is_none() => return Err("Choose the project the team works in.".into()),
        Some(issue) => on_issue(issue, typed),
        None => (typed_task(typed)?, filled(&typed.branch), None),
    };
    let (focus, close_when_merged, accounts) = (typed.focus, typed.close_when_merged, typed.accounts.clone());
    let free_builds = typed.free_builds && close_when_merged;
    Ok(Plan {
        flow: flow.to_string(),
        project,
        task,
        branch,
        workspace_name,
        focus,
        close_when_merged,
        free_builds,
        accounts,
    })
}

fn merged_flags(close: bool, free: bool) -> Vec<String> {
    let flags = [(close, "--close-when-merged"), (close && free, "--free-builds")];
    flags.into_iter().filter(|(on, _)| *on).map(|(_, flag)| flag.to_string()).collect()
}

fn on_issue(issue: &IssueTask, typed: &Typed) -> (Task, Option<String>, Option<String>) {
    let prompt = issue.edited(&typed.prompt);
    (
        Task::Issue { key: issue.key.clone(), source: Some(issue.source.clone()), prompt },
        changed(&typed.branch, &issue.branch),
        changed(&typed.workspace, &issue.workspace_name()),
    )
}

fn typed_task(typed: &Typed) -> Result<Task, String> {
    match (filled(&typed.prompt), filled(&typed.issue)) {
        (prompt, Some(key)) => Ok(Task::Issue { key, source: None, prompt }),
        (Some(prompt), None) => Ok(Task::Prompt(prompt)),
        (None, None) => Err("Say what the team should do, or give an issue.".into()),
    }
}

fn filled(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn changed(text: &str, prefilled: &str) -> Option<String> {
    filled(text).filter(|text| text != prefilled.trim())
}

pub(super) fn refusal(reason: String) -> String {
    let conflict = reason.contains("cannot be used with") && reason.contains("--issue") && reason.contains("--prompt");
    if conflict { TOO_OLD.to_string() } else { reason }
}

fn flag(name: &str, value: Option<&String>) -> Vec<String> {
    value.map(|value| vec![format!("{name}={value}")]).unwrap_or_default()
}

impl Plan {
    pub(super) fn args(&self, folded: bool) -> Vec<String> {
        let mut command = self.args_in(project_args(self.project), folded);
        if self.focus {
            command.push("--focus".into());
        }
        command
    }

    pub(super) fn args_there(&self, spot: &Spot, folded: bool) -> Vec<String> {
        self.args_in(spot.starting_args(), folded)
    }

    fn args_in(&self, place: Vec<String>, folded: bool) -> Vec<String> {
        let mut command = args(&["flow", "run", &self.flow, "--json"]);
        command.extend(place);
        if folded {
            command.push("--folded".into());
        }
        command.extend(match &self.task {
            Task::Prompt(prompt) => flag("--prompt", Some(prompt)),
            Task::Issue { key, source, prompt } => {
                [flag("--issue", Some(key)), flag("--source", source.as_ref()), flag("--prompt", prompt.as_ref())]
                    .concat()
            }
        });
        command.extend(flag("--worktree", self.branch.as_ref()));
        command.extend(flag("--workspace-name", self.workspace_name.as_ref()));
        command.extend(account_args(&self.accounts));
        command.extend(merged_flags(self.close_when_merged, self.free_builds));
        command
    }
}

#[cfg(test)]
mod tests;
