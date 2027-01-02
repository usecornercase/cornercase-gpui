# Changelog

Every pull request that changes the app adds a section here for its new version. The section becomes the notes of the GitHub Release and shows up in the window's update dialog, so write it for users.

## 0.1.159

- **Choose your bot's face.** The bot form has a Look row under the face: scroll it sideways and pick one of eleven botijos, or `default` for the one its name gives. The face you pick shows in every cornercase window. It needs cornercase 0.14.42 or newer.

## 0.1.158

- **Bots get living faces.** Each bot is drawn as a botijo made from its name, the same face cornercase's other windows show. It thinks while the bot answers, works while a routine runs, waits when the bot asks you for something, and shows when an answer arrived or a turn failed. It only moves when its state changes or under the pointer. The face colour picker in the bot form is gone, since a bot's face is now the same everywhere.

## 0.1.157

- **Give agents names and colours.** Use ⋯ on an agent here or on another machine to rename its row or choose a background colour in this window. Clear either choice from the same menu.
- **See a flow start in one row.** Agents shows “Loading flow…” as soon as the team appears, then the folded group. Its branch identifies the group while the agents update their titles. Expand it to see the roles.
- **Make room for Agents.** Settings › Appearance › Sidebar remembers Show Projects and Show Workspaces separately. Hide either list or both and get them back from the gear.

## 0.1.156

- **Reorder agents in the sidebar.** Drag an agent above or below a sibling. The insertion line shows where it will land, and the window keeps the order as statuses change.

## 0.1.155

- **Copy from a peek card.** The card that shows a file or a page under the pointer has a copy button before its open buttons: on a file it copies the path as the header shows it, with its lines (`src/app.rs:12-30`); on a page it copies the whole address, not the shortened one in the header.
- **A flow started on a machine says what became of its personas.** With cornercase 0.14.22 or newer, the personas sent with the run, the ones the machine kept in a different copy of its own (the run follows those) and any that could not go now show as notices, instead of being left unsaid.

## 0.1.154

- **Your own agents say where they run too.** While a machine shows its work here (one you have not hidden), the agents section ends this computer's agents with its name (`▭ mac`), as a machine's agents end with theirs (`☁ vps`). Name this computer in Settings › Machines; left empty, the computer's own name is used (its host name on Linux). On a narrow sidebar the `+N` of a folded agent is dropped first, then the name. It needs cornercase 0.14.17 or newer; with an older one, or with no machine shown, nothing changes.

## 0.1.153

- **The Browser panel leaves your own Chrome alone on a Mac.** It ran Google Chrome itself, hidden, and while it did, Chrome from the Dock or Spotlight opened no window. It now runs Chrome's headless shell, downloaded the first time you open the panel (about 100 MB, kept in `~/Library/Application Support/cornercase-gpui`) and updated by itself. A `chrome-headless-shell` on your `PATH`, Google Chrome for Testing or `CORNERCASE_GPUI_CHROME` is used instead when there is one.
- If the download fails, the panel uses the browser it finds and says so on its start page, with **Use Chrome's headless shell** to try again.

## 0.1.152

- **Much less see-through, so the whole window reads as one theme.** Over a bright desktop, a bot's chat and the window's frame turned grey, with dim text and **Send** hard to see, while the sidebar stayed dark. cornercase dark and the themes built on it now draw the window's glass at 92 % and the panes at 97 % (55 % and 65 % before), the light themes at 95 % and 97 % (82 % and 85 %). If you want the glass back, set **Window glass** and **Terminal panes** in Settings › Appearance › Transparency.
- Dim text in a bot's chat (steps, times, the line beside the bot's name), in the list of bots and in the status bar is easier to read, and **+N steps** stands out from the steps under it. Solarized Light and Solarized Dark have clearer dim text.
- In a bot's chat, the message field, **Send** and **New messages** sit in the same column as the messages, and **Send** is grey, not faded blue, while there is nothing to send.
- Settings › Appearance now checks each text's contrast with a black and a white desktop behind the glass, on the panes too (at `CORNERCASE_GPUI_OPACITY`'s opacity when you set it), so a see-through theme of your own may show red where it showed green.

## 0.1.151

- **Double-click the title bar on a Mac.** A double click on the empty part of the window's top row (beside the cornercase name, or between the tabs and the split buttons) now does what System Settings › Desktop & Dock › "Double-click a window's title bar to" says: zoom the window (Fill zooms it too), minimise it, or nothing. A double click on a tab still renames it.

## 0.1.150

- **Fold a whole sidebar section.** Click **Projects**, **Workspaces** or **Agents** to put its list away under its title (`▸`), and again to bring it back (`▾`); where sections share a column, the others take its room. A folded title says how many rows it hides (Projects and Workspaces only while counts are on in Settings) and shows a mark when one of them needs you.
- The fold is kept by cornercase, so every window of that server and cornercase's own window show it, and it survives restarts. It needs cornercase 0.14.1 or newer; with an older one the titles stay as they were.

## 0.1.149

- **Pick which personas to import.** Import's Check now lists every persona of a file, folder, address or repository by its divisions (Engineering, Design… as the source names them), with nothing ticked: tick a division to take all of it, or single personas, and filter by name to find one. Those that replace yours say so, and those that cannot be imported (a name twice in the source, a name one of yours has, a file that is not a persona) say why in red.
- **Import asks once more** before it brings them in, with what the personas are (prompt text your agents follow without asking), where a web source came from and that nobody reviewed it, and which of yours they replace. Picking personas needs cornercase 0.13.118 or newer.

## 0.1.148

- **Personas for your flows' roles.** A persona says how an agent works (a code reviewer, a careful tester), written once and followed by any role on any agent. **Personas** in the Flows sheet lists yours and those you imported, with where each came from and the flows that follow it, and the files it cannot read in red with why.
- **Write your own** with New, or change one with Edit: its emoji, name, description and instructions. Leaving a changed form asks first; an edited persona keeps its id, so the flows that follow it keep it.
- **Import some** from a file, a folder, an address or a GitHub repository such as `msitarzewski/agency-agents`: Check lists them, with the ones that replace yours, and says they are prompt text your agents follow without asking, before Import brings them in. Picking only some of a repository waits on cornercase (usecornercase/cornercase-terminal#939).
- **Pick one on a role**: the flow editor has a Persona row on every role and on the orchestrator, `none` or one of yours, and names in red a persona you no longer have. The plan, the team's cards and a role's chips show it beside the agent and the model.
- Removing a persona asks first and names the flows that follow it, which will not start until another one is picked; running flows keep their copy. Personas need cornercase 0.13.117 or newer.

## 0.1.147

- **Bots have a place of their own.** A new button at the top of the rail opens your bots, and it is always there, so you can tell the window has bots even before you make one. It counts the answers you have not read, and pressing it again takes you back to where you were.
- **The page reads like a chat app.** The sidebar lists your bots, each with its own face, the start of its last message, when it came and how many answers you have not read; the chat of the one you pick fills the window, and opening the page shows the bot you looked at last. A bot that is thinking or asks for a secret says so on its row.
- **With no bot yet**, the page says what a bot is and offers **New bot** and three ideas (a pull request reviewer, a morning news digest, a release watcher) that fill in its form for you.
- **A friendlier New bot form.** Your bot's face sits at the top and you pick its colour; then come its name, what it is for (with the same three ideas to start from), the agent and its access as two cards. Model, effort, account, following agents and chat apps wait under **More options**, and agents that cannot be a bot are named in one line instead of a row of greyed chips.
- The Bots section between the projects and the workspaces is gone. Removing a bot now leaves you on the Bots page, and ⇧⌘I with no bot opens it.

## 0.1.146

- **Usage › Stats opens on how much your agents did at once.** A gauge shows the parallel factor (`3.4×`), beside `Your agents did 9h 47m of work in 2h 51m on the clock`, the time that gained over one agent at a time, and bars for agent work, wall time busy and the most agents at once. The gauge and the numbers count up when the sheet opens.
- **Pick 24 h, 7 days or total above it** (the same choice as By agent's), and the whole top of the page follows: the gauge, the sentence and four tiles with agents started, prompts, tokens out and merged pull requests. Under 24 h each tile says how the day compares with your 7-day average; under 7 days and total, how much a day.
- **A chart of agent hours per day** over the last 26 weeks, with the 7-day average, your record day marked and named, and a tooltip for each day.
- **The heatmap shows the months**, has a tooltip on every block (`Nov 14 · 3h 20m`), marks the newest one, and says your streak, your best day and how many days had agents at work.
- The table with every counter stays below the chart, beside the heatmap.

## 0.1.145

- **A linked machine's bot has its details too.** Its row's `⋯` (or a right click) and the `⋯` at the top of its chat offer **New conversation…**, **Details…** and **Copy path**, and a click on its name at the top of its chat opens the same card: `The bot Notes on vps`, read from that machine. It shows its folder as that machine has it (Copy path says it is on vps, not on this Mac), its agent, model, access and secrets, what it is for, the agents it started there with **Show**, which shows that agent's tab on the machine, and its routines with their next run.
- It only reads: change the bot, its secrets and its routines on that machine (its last line says so), in its window or with `cornercase --remote`. While the machine cannot be reached the card says why, and **Try again** reads what it is for once it is back.
- With keys alone, Tab reaches the card's **Copy path**, **Try again** and each **Show**, Return or Space presses the one with the ring, and Escape closes the card.

## 0.1.144

- **A bot's chat shows the agents it starts.** With cornercase 0.13.91 or newer, when a bot starts an agent its chat says so, such as `started claude in cornercase › fix/ci-482`, with **Show**, which leaves the chat and shows that agent's tab.
- **And when they finish.** When the agent is done its chat shows its last message, folded to three lines (a click, or Return or Space, opens it whole and folds it again), with a done or failed mark, and the bot then answers with what it made of it; the chat counts that answer's time and steps as it works.
- **And when one needs you.** When an agent waits for you, the chat shows the end of its screen and **Go to agent**. The bot does not answer then: the agent's own notice tells you.
- **A line whose agent closed**, or one of an earlier run of the server, reads `closed` and has no Show.
- **The sidebar says which bot started an agent.** A tab's and an agent's details read `claude · by PRs · Opus 5.5 · …`, and follow the bot when it is renamed.
- **Follow agents in New bot and Edit bot…**: untick it so the bot is not told when its agents finish or need you; its agents still say `by` it. Edit sends it only when you change it.
- **The bot's card lists the agents it started** that are still open, under **Agents it started**, each with its status, its title, where it runs and **Show**, which closes the card and shows that agent's tab.
- Tab reaches Show, a finished message and Go to agent, in the order of the lines, and scrolls the chat to them.
- **What waits**: a linked machine's bot shows these lines without Show or Go to agent (they say `on vps`), and its agents' rows do not say `by` it yet.

## 0.1.143

- **Schedule a bot's routine or reminder from the window.** With cornercase 0.13.85 or newer, a bot's **Routines** (in its chat's header, or **Routines…** in its `⋯`) has **Schedule…**, and its empty page **Schedule a routine…**: the form opens on every day at 09:00 with the keys in its prompt, and asks only what a bot needs, what it should do, when and a name. The bot answers in its chat with its own agent, model and account. Choose a one-off time instead and it is a reminder.
- **Edit a bot's routines and reminders.** The pencil on one that can still run opens the same form with its values, and sends only what you change.
- **The Queue lists your projects' entries only.** A bot's routines, reminders and runs are in that bot's Routines, and the Queue's last line says how many there are, such as `2 bot routines: in each bot's chat, under Routines`.
- **Clear started says when it takes your bots' runs too.** It still clears them (cornercase has no way yet to leave them), its tooltip says so, and the line that offers Undo says how many were your bots'.
- **The Queue takes the keys when it opens**: typing filters at once, Tab reaches **Schedule…** (and the empty page's buttons), Return or Space presses the one with the ring, and the keys come back after the form closes.
- A failed or missed run of a project's entry is told while a bot's Routines shows, since that list does not show it.

## 0.1.142

- **A bot's details in one place.** Press the bot's name at the top of its chat, or choose **Details…** in its menu (its row's `⋯` or the chat's `⋯`), to see everything about it: its folder with **Copy path**, its agent, model, effort and account, its access (full access in red), how many secrets it keeps, the secrets it is waiting for, the day it was made, what it is for, and its routines with their next run or `paused`. It follows changes while it is open. **Routines…** opens what it does on a schedule and **Edit bot…** its form; Tab reaches every button and Escape closes it. What it is for needs cornercase 0.13.96 or newer. A linked machine's bot has no details yet, as it has no menu.
- **Select and copy text in a bot's chat.** Drag over its answers, your messages and its errors, across paragraphs, lists, links and code blocks, then press ⌘C (Ctrl+Shift+C on Linux and Windows) to copy what you selected, as it is shown. A double click takes a word, a triple click a whole paragraph, code block or message, and a drag past the top or bottom scrolls the chat. A click on a link still opens it, and a click elsewhere clears the selection. The copy icon of each answer still copies its Markdown.

## 0.1.141

- **The bots of your other machines show in the Bots section.** Under this computer's bots, each linked machine that has a bot gets a heading with its name, and its bots are listed under it with their state, agent and model, and unread count, as this computer's are. A bot made on a machine shows up by itself within a second or so.
- **A machine's bot chats from this window.** Pressing its row opens its chat in place of the panes, read and written through that machine's cornercase. The header says `on vps`, and the field, Stop, Retry, New conversation and the examples all work. Showing the chat marks its answers read there.
- **A machine's bot's answers are told once**, as this computer's are: a toast that names the bot and its machine (`PRs on vps: …`), with Show, and a desktop notification while the window is behind. ⇧⌘I goes to a machine's bot with an unread answer, after this computer's, and Search finds a machine's bot by its name or by the machine's.
- **A bot here and a bot of the same name on a machine stay apart**: two rows, two chats, two drafts, and a message never goes to the other one.
- **While a machine cannot be reached**, its bots stay listed, dimmed, with the reason under its name, and a message is not sent (`vps unreachable: nothing was sent`; your text stays in the field). They come back by themselves.
- **What a machine's bot does not have yet**: the chat apps icon and Routines in its chat's header, Run again on a failed run (its runs show in its chat, as here), and a `⋯` menu, so it cannot be made, renamed, edited or removed from here, nor its secrets set (do that in that machine's window, or with `cornercase --remote`). A window that is itself on another server (`--remote`) lists none of the bots of that server's machines yet.
- **A machine's bot that asks for a secret** says so on its row and in its chat, as this computer's do, but the dialog that gives it is for this computer's bots only for now: give it on that machine.

## 0.1.140

- **A bot's routines show in its chat.** With cornercase 0.13.85 or newer, when a bot does something on a schedule you asked for ("every weekday at 9, tell me which of my PRs are blocked"), each run shows in its chat as one block where it started: its name and time, its steps folded, then its answer, `Answering…` while it works. A run that failed shows why and offers **Run again**. Lines that come in while you talk to the bot stay out of the block, and a run never changes the answer you are waiting for.
- **Routines in a bot's chat.** The chat's header has **Routines** (in a narrow window it gives way to the bot's name, and stays in the chat's `⋯` menu), and the bot's menu **Routines…**: they open what the bot does on a schedule, with each routine's runs under it. Start now, Pause, Resume and Remove (with Undo) work there, and a click on a run that answered closes it and shows the chat at that run's block.
- **A bot's row tells its next run.** While the bot is idle, its row in the sidebar reads `next 09:00` in place of its agent, and its spinner turns while a routine's run answers.
- **A routine's answer names the routine.** Its toast reads `PRs · Review PRs: …`, and Show opens the chat at that run's block.
- **The Queue reads a bot's entries.** A bot's routine shows `bot prs` as where it runs, a run that answered reads `Answered`, and **Open chat** shows its answer. A bot's entries offer no Edit here: ask the bot to change them, or use `cornercase queue edit`. Scheduling a bot's routine from the window comes next; meanwhile, ask the bot.
- **Removing a bot names what it scheduled**, since its routines and reminders go with it.
- **An empty chat offers a fourth example** that sets a schedule, and says that a bot answers on a schedule too.
- Tab reaches Routines and Run again in a chat, and Return or Space presses them.

## 0.1.139

- **See and change the passwords a bot keeps, in Edit bot….** With cornercase 0.13.100 or newer, the form has a **Secrets** section listing each secret by name and when it was saved. **Add…** saves a new one, **Replace…** gives a saved one a new value, and **Remove** takes one away after asking. Each opens over the form and saves at once with its own button, so what you typed in the form is still there when it comes back.
- **The value is typed behind bullets and never shown again.** It goes to cornercase only, the field is emptied as it is sent, and a name cornercase would refuse is said before anything is sent.
- **A bot's chat says how many secrets it keeps** after its agent and model in the header, such as `2 secrets`, and says so in red when they cannot be read.

## 0.1.138

- **A bot's form has a Chat apps row.** With cornercase 0.13.107 or newer and Telegram or Discord paired, New bot and Edit bot… let you choose when the bot's answers also reach your chat apps: **While away** (the default: only while away is on), **Always** or **Off**. A message you write to a bot from a chat app is answered there whichever you choose. Edit bot… sends the choice only when you change it. Tab reaches the three choices, and Return or Space picks the one with the ring.
- **With no chat app paired, the row says where to pair one**: `Pair Telegram or Discord in Settings › Remote`. A click, or Return on it, closes the form and opens that page.
- **A bot's chat shows a small phone in its header while its answers also go to a chat app**, and its tooltip says which.

## 0.1.137

- **Give a bot the password it asks for.** With cornercase 0.13.101 or newer, a bot that needs a password or a token it does not have can ask you for it. Its row in the sidebar says `asks for a secret`, its chat's line has **Give…**, and a dialog shows the bot's reason with a masked field for each value. **Save** keeps them encrypted for that bot only, **Not now** (or Escape) leaves the question waiting, and **Never** turns it down. The value never goes through the chat.
- **The dialog never takes your keys by surprise.** It opens by itself only while you are looking at that bot's chat with nothing typed in its field. Anywhere else a toast tells you, with **Open**, and a desktop notification does while the window is in the background.
- **A pasted password keeps what you copied.** A line break at its end is left out, and a paste with a tab or a line break inside is refused with a note, instead of being saved with a space nobody could see.

## 0.1.135

- **The small copy icon says what it copied.** On a bot's answer, a Flow's message and a Queue run's conversation, a press on the copy icon now answers `Copied the answer` or `Copied the message`, as every other Copy in the window does. Before, nothing told you whether the press took. Several copies in a row count in one toast instead of stacking.
- **Opening a bot's steps no longer says there are new messages.** In a chat scrolled up while the bot was still working, a press on `+N steps` of its last run showed `New messages` although nothing had arrived. It now shows only when a line does.

## 0.1.133

- **A new bot's setup shows in its chat.** With cornercase 0.13.89 or newer, a bot made with what it is for sets itself up at once. Its chat opens on `setting up`, and the row under it now says how long the bot has been at it and how many steps it took, where it only said `Thinking`.
- **Retry runs a failed setup again.** When the setup fails, Retry under the error sets the bot up again (`Setting up…` while it is on its way), instead of offering nothing.
- **The New bot form says what filling in What it's for starts**: once made, the bot sets itself up from it at once, and left empty it starts nothing and spends no tokens until you write to it.

## 0.1.130

- **New bot and Edit bot… say what a Gemini CLI or GitHub Copilot CLI bot can read.** With access through cornercase, a bot of these two agents reads and writes only in its own folder, and the note under Access said it reads anything. With cornercase 0.13.86 or newer the note follows the agent you choose; for the other agents it reads as before.

## 0.1.126

- **⌘. takes the newest toast away** (Ctrl+Shift+. on Linux and Windows), from anywhere in the window, also under a dialog. Until now only a click on its ✕ did, or waiting 4 to 15 seconds. It only takes the toast away: an agent that needs you keeps its mark in the sidebar and ⌘B still goes to it, and a bot's unread count stays, so ⇧⌘I still goes to it. Esc leaves toasts alone, since it belongs to the program in the pane.
- **Toasts no longer stand over the field you are typing in.** They stay at the bottom right, but while the field that has the keys is under them (a bot's chat's field and Send, the TODO panel's New TODO, the Browser's "What should change?") they stand at the top right, and a tall stack stops short of a search or filter field you type in at the top.

## 0.1.125

- **A bot's chat works with keys alone.** Tab and ⇧Tab (Shift+Tab on Linux and Windows) go from the chat's field to its buttons: New conversation, the `⋯` menu, the examples of an empty chat, Retry and Stop. The one you are on has a ring, and Return or Space presses it. The `⋯` menu opens with its first entry lit, so ↓, ↑ and Return go on from there. Tab never reaches the chat behind an open dialog or panel.
- **Retry sends everything the failed answer was asked.** When several messages were held while a bot answered, the next answer took all of them, and Retry used to send only the last one again. It now sends them all, as the bot got them.
- **A message that Stop dropped says so.** Messages still held when you press Stop are dropped, and their bubbles now read `Dropped` and are dimmed, instead of showing a time as if they had been sent. A message you send while the stop is on its way is not dropped, and keeps its time.

## 0.1.124

- **Code is coloured by its language.** A code block in a bot's answer, a Recap, an issue, a Queue run's messages and the update notes is now coloured as code, when its fence names a language (` ```rust `, ` ```sh `, ` ```json `, ` ```toml `, ` ```ts `, ` ```python `, ` ```diff `, ` ```yaml ` and many more), in your theme's colours, light or dark. A block with no language, or one the window does not know, stays as it was.
- **The Files panel colours TOML files and diffs too**, and in a shell script a command's arguments no longer take the colour of its name.

## 0.1.122

- **Closing a dialog while it starts something on a linked machine keeps you where you are.** This holds for a new workspace, an agent on an issue, a flow and a login tab. The window used to jump to the new tab once the machine listed it, even in the middle of what you were typing elsewhere. Now the toast says what started and the new tab's row shows in the sidebar.
- **A dialog left open until the machine answers still takes you to the new tab**, as before.

## 0.1.118

- **Settings left open while cornercase's settings cannot be read no longer asks for them again and again.** It used to read them once more each time anything changed in the window, such as an agent at work, a resize or a theme change. Now it reads them again only when cornercase starts again, its settings change or the window connects to it again, so it still shows them by itself once they can be read, and Try again still reads them at once.

## 0.1.117

- **Know when a bot answers.** With cornercase 0.13.77 or newer, when a bot answers (or fails) in a chat you are not looking at, a toast shows the bot's name and the first words of its answer, and **Show** opens its chat. While the window is in the background, a desktop notification tells you too; on macOS a click on it opens the chat. An answer you already read in cornercase's own window, or that a script waited for, is not told again.
- **⇧⌘I takes you to your bots** (Ctrl+Alt+Shift+I on Linux and Windows): to a bot whose answer you have not read, else back to the bot you looked at last; press it again for the next one.

## 0.1.116

- **Searching Settings while Appearance is open shows the results.** Typing in Settings' search field on the Appearance page used to leave the page as it was. Now the matching settings show, as on every other page, and clearing the search brings Appearance back. A theme's name, such as Nord, also finds the Appearance page in Settings' search.
- **While Settings cannot read cornercase's settings, a search says so** and lists Settings' own pages that match.
- **A setting no longer shows an older value when two changes answer out of order**, and what you type in a field while its change is being saved is kept.

## 0.1.115

- **Edit and rename your bots, and open their folders, from the window.** A bot's `⋯` (on its row, with a right click, or in its chat's header) now offers **Edit bot…**: the New bot form with the bot's name, model, effort, account and access, which sends only what you change, from the bot's next message on. **Rename bot** renames it right in the sidebar, and so does a double click on its row. **Open in…** and **Copy path** reach the bot's folder. What a bot is for (its `bot.md`) is not shown in the form yet: it needs usecornercase/cornercase-terminal#876.

## 0.1.114

- **In a narrow window, Settings shows each agent's settings whole.** Below about 860 px wide, each agent's mode and extra arguments go under its name, each under its own label, instead of squeezing the name to a few letters a line. In a usual window nothing changes.
- **Every theme and the terminal's 16 colours stay inside their card.** The theme previews go as many on a line as fit: two at 900 px wide, one at the least width. Below about 670 px the 16 colours show in two halves, each colour above its bright version. A project's command of several lines wraps inside its card.
- **Usage's Refresh and Copy card link stay whole in a narrow window.** The "updated…" words shorten first.
- **A setting changed elsewhere while Settings was reading shows by itself**, instead of waiting for something else to happen.

## 0.1.113

- **Make and remove your bots from the window.** With cornercase 0.13.77 or newer, **New bot…** (in the sidebar's Projects `+`, the Bots section's `+`, or ⌘E, Ctrl+Shift+E on Linux and Windows) opens a form for the bot's name, agent, model, effort, account, access and what it is for. Type a name and press Return and the bot's chat opens, ready for your first message (with the keyboard alone this needs an agent that can run through cornercase; Codex can only have full access, which you pick with the mouse). **Remove bot…** in a bot's `⋯` or right-click menu asks first; while the bot answers, stop it first. Editing and renaming a bot, and opening its folder, still happen in cornercase's own window or with `cornercase bot edit`.

## 0.1.112

- **A focused field's outline is whole in every dialog.** In **Start an agent**, **Start a flow** and **Start work on an issue**, the outline of the field you type in was cut off at the dialog's left and right edges, and so was a ticked box's glow there and in the questions of the Worktrees sheet. They now show whole, as in **New workspace**.
- **In a short window, Start work on an issue opens at the issue.** Its number and title and the **Start now** / **Schedule** switch show first at every window size, so you see which issue you are starting work on before you type. What you type still goes to **Model** (to **When** when scheduling), which then scrolls into view. Start a flow opens at its top too.
- **In a short window, Tab to the last field of Start work on an issue shows the rest of the form.** When the agent starts in a tab, Tab to **Effort** (or **Model**, for an agent without Effort) now shows the **Where** line and the note under it, as Tab to **Workspace name** already showed its note.

## 0.1.111

- **Write to your bots from the window.** With cornercase 0.13.77 or newer, a bot's chat has a field at its bottom: type and press Return to send, ⇧Return for a new line; a paste keeps its lines, and the field grows up to six lines. A message sent while the bot is answering waits, marked `Held`, and goes next. **Stop** on the answer's row ends it, **Retry** under a failed answer sends your message again, and **New conversation**, in the chat's header, asks first and then starts a fresh conversation that keeps the bot's memory. If a message cannot be sent, it goes back into the field with the reason. Each bot keeps what you were writing while the window is open, and an empty chat offers three examples to start from. Stop, Retry and New conversation need a mouse for now. Making, editing and removing a bot still happen in cornercase's own window or with `cornercase bot`.

## 0.1.110

- **Your bots in the sidebar, and their chats.** With cornercase 0.13.77 or newer, a **Bots** section lists your bots (the agents of your own that live outside any project) below the projects: each shows its agent and model, a spinner while it thinks, and how many answers you have not read. Click one, or find it by name in Search (⌘F) and press Return, to see its chat in place of the panes: what you wrote (a message that waits for a running turn says `Held`), the steps it takes (past three they fold under `+N steps`; click to see them all), its answers in Markdown with a copy button, errors, and a line with a spinner and the time while it thinks. A chat opens at its newest line and stays there as lines arrive; ↑ ↓ PgUp PgDn scroll it, and a `New messages` button shows when one arrives while you read higher up. Showing a chat marks its answers read, and no key you type there reaches a terminal behind it. ⌘1…9, a project or a workspace takes you back to the panes. Writing to a bot from this window, and making, editing or removing one, come in a later release: until then, use cornercase's own window or `cornercase bot say`, `cornercase bot new` and `cornercase bot remove`. With an older cornercase on this computer the section says what it needs.

## 0.1.109

- **In a narrow window the Issues sheet's filters stay whole.** When the window is too narrow to hold the filter, **Include closed** and both people filters on one row (under about 730 px with the usual trackers), **Include closed** moves up beside the trackers' tabs. The filter keeps room for what you type and both people filters keep saying which filter they are and what they are set to. A chosen person with a long name ends in "…", and pointing at the filter shows it whole. In a usual window nothing changes.
- **In a narrow window a token's button stays inside its card in Settings.** A token's field (Telegram, Discord and the trackers' tokens) narrows so **Connect**, **Replace** or **Checking…** stays whole beside it, and a text field narrows to its card instead of running past it. **UI › Sidebar**'s choices wrap onto a second line and the transparency sliders narrow. In a usual window nothing changes.

## 0.1.107

- **After a dialog closes, the keys are back where they were.** In the Issues sheet, after you close **Start work on an issue** with Escape or Cancel, ↓ and ↑ move through the issues again, Return opens it again and typing goes into the filter, in a narrow window and a wide one. The same holds for a dialog opened over Search or another sheet, over a docked panel, or while you rename something in the sidebar: the keys go back to the field or panel you were in, and to the terminal when that is gone.
- **In a short window a dialog keeps its title and its buttons in view.** **Start work on an issue**, **Connect to a server** and the other dialogs that could be taller than the window now scroll their contents between the title and the buttons. In **Start work on an issue**, Tab brings each field into view, and the line that says why it cannot start yet shows above the buttons. In a window 800 px tall or taller, **Start work on an issue** looks as before.

## 0.1.106

- **Pair the cornercase phone app from Settings › Remote, and forget a paired one.** With cornercase 0.13.78 or newer, once the Phone app switch is on, the **Pair a phone app** row under it shows the code to scan with the cornercase app on your phone; when the app pairs, the dialog closes and says `A phone app connected`. Each paired app has a row with its name and the day it paired, and its trash asks before forgetting it: the app is disconnected at once and has to be paired again. Two apps of one name paired the same day are numbered in the order they paired. The Phone app section now sits right after Browser, as in cornercase's own window, also before an app is paired.

## 0.1.105

- **In a narrow window the Issues sheet keeps an issue readable.** When the window is too narrow for the list and an issue side by side (under about 710 px wide), the sheet shows one at a time: the list, and the issue you choose across the sheet's whole width, with **‹ Issues** at the start of its top row to show the list again. ↓ and ↑ go from issue to issue there, and typing in the filter or changing a filter shows the list. In a window a little wider (up to about 880 px), the list narrows so the issue keeps room for its buttons and a readable line, and a list you widened by dragging its border gets that width back when the window widens again. In a usual window nothing changes.

## 0.1.104

- **Close once merged, Free the build folders and a queue run's result say beforehand when this computer's cornercase is too old.** With the window on another computer's newer cornercase, when the cornercase on this computer is older than the release each needs (0.13.33 to close the agents once the pull request merges, 0.13.64 to free the build folders too, 0.13.51 to show what a queue run did), the box in Start a flow… or on a run's page now rests and says `Needs cornercase 0.13.33 or newer on this Mac (it has 0.13.27).`, and the Queue sheet says above its list that showing what a run did needs it, instead of ending in an error after the press. On a run's page, a box that rests now shows the run's choice: ticked when it closes its agents once merged or frees its build folders. With the window and cornercase on one computer nothing changes.

## 0.1.103

- **In a short or narrow Issues sheet, an issue's description no longer disappears under its header, and its buttons can be scrolled to.** When the header (its state, title, people, labels, Start…, Schedule…, Start a flow…, open and copy) would leave the description less than its heading and a line, the header scrolls on its own, with a small arrow at its bottom edge while there is more below: scroll over it to reach the buttons, while the description keeps its heading and first line in view. An issue with many labels or people shows this in a taller sheet too. In a usual window nothing changes.

## 0.1.102

- **Copy command when cornercase on another machine cannot update itself.** With cornercase 0.13.53 or newer on this computer and on that machine, when Update cornercase on a linked machine finds that its cornercase cannot replace itself (Homebrew, a folder it cannot write), the toast names the release and the command to run there, and **Copy command** copies it. The page of a server that runs an older cornercase shows the same answer with **Copy command** under it. Once copied, a toast says on which machine to run it.

## 0.1.101

- Nothing you can see or do changes. The window now asks in one place which cornercase release each of the server's features needs.

## 0.1.100

- **The line under a scheduled entry's title no longer starts or ends a line with a dot, and the line under an issue's title no longer runs past the sheet's edge.** In the Queue sheet, the line under an entry's title (its agent, mode, place and accounts), and in the Issues sheet, the line under an issue's title (whom it is assigned to, who opened it, when it changed, then its labels), now break between whole facts when they do not fit (the Issues line on a narrow window, the Queue line in its column), with the dots only between two facts on one line, as on a flow's page. A fact too long for the whole line wraps between its words; nothing is cut. A worktree's risks in the Worktrees sheet, a recap's byline and a stacked pull request's heading wrap the same way.

## 0.1.99

- **cornercase's update dialog says what `cornercase update` did.** With cornercase 0.13.53 or newer, Install shows the version it put on disk and offers the restart on it, also when that version was already installed. When this cornercase cannot replace itself (Homebrew, a folder it cannot write), the dialog shows the command that installs the release and **Copy command** copies it, with a toast saying to run it in a terminal; a toast with Details tells you too if the dialog was closed. If `cornercase update` finds no release newer than the one on disk, the dialog says so instead of showing an install.
- **On another machine, an update says which version is on disk there**, and that its server keeps running the release it started with until it restarts. This covers the dialog when the window is on that machine, the toast of Update cornercase on a linked machine and the page of a server that runs an older cornercase. They also say when the machine was already on the latest release, or give the command to run there when it cannot update itself. This needs cornercase 0.13.53 or newer on this computer and on that machine.
- **With an older cornercase, the dialog says which computer needs 0.13.53** where it used to name an upstream issue.

## 0.1.98

- **The Worktrees sheet adds up the builds of merged worktrees and frees them in one go.** With cornercase 0.13.70 or newer, its footer says how much the build folders of merged worktrees take (`· 6.2 GB of builds in 4 merged worktrees`), and **Free merged…** beside it first lists each worktree with the folders that go and their sizes, and each one that keeps its builds with why (a program runs in it, or a build folder holds a git checkout), then frees them and says in one toast what went and what stayed. It frees every merged worktree of the sheet, whatever the filter shows. A worktree where a program runs keeps its builds; Free builds… on its own row still frees it, after asking. The button needs cornercase 0.13.70 or newer on this computer too, which matters when the window is on another machine: below it, the footer says so in its place. On a narrow window the footer's figures wrap onto more lines, each one whole.
- **Free builds… on a worktree's row names a folder it could not delete or had to keep**, where its toast said only `cornercase worktrees: failed`.

## 0.1.97

- **A flow's run says when a role's agent exited, and brings it back.** With cornercase 0.13.71 or newer, a role whose agent exited by itself (a crash, a stray signal, `/exit`) while its run goes on reads `exited` in orange on the run's page, in its plan and in the Flow panel, and its box has a dashed edge. The page and the runs list say whose agent exited, and the workspace's row says how many. Next to Stop on the run's page, and in the workspace's menu, `Reopen 1 exited agent` starts it again in its own pane. When the workspace also keeps closed agents, cornercase brings those back first and the button says so (`Reopen 2 closed agents`, then `Reopen 1 exited agent`); only one reopen of a workspace runs at a time. Stop no longer fails when the orchestrator's agent is the one that exited. With an older cornercase nothing changes.
- **A merged run whose build folders could not be freed is told as a failure.** With cornercase 0.13.72 or newer its toast is orange instead of green, and cornercase's sentence no longer ends with its own `▶ on the workspace reopens them`. Reopen agents stays on it, since the agents closed all the same. With an older cornercase the toast stays green, as before.

## 0.1.96

- **The tunnels menu and Ports now show the tunnels other windows and programs hold to a linked machine**, as they already did for a server you are connected to: each one is a row in the machine's section (`⇄ 3000 · in another program`) with Close and Forget, and Ports marks that port `⇄ elsewhere`. This needs cornercase 0.13.67 or newer running on this computer; with an older one the menu says so. A machine that is down keeps the tunnels it last sent, shown as such, with nothing to act on. The count in the status bar is still the tunnels this window holds.
- **A tunnel says when its server stopped or restarted.** Its row shows `down` with that reason and is tried again as before, and a Chrome opened to a machine says it in its message. This needs cornercase 0.13.67 or newer on this computer.

## 0.1.95

- **A release's notes on GitHub now also hold the versions that never got a release of their own.** The next release's page, and GitHub's notice of it, list such a version's changes under its number, below the release's own. The window's update dialog already showed them.

## 0.1.94

- **What the window shows of another machine can no longer come from a different run of its cornercase.** A machine's workspace, tab and project numbers start again when its cornercase restarts, so what the window asked for in the moment before it noticed (a workspace's ports, changes or files, a tab's view, a project's flows) could be answered with whatever now has that number there. With cornercase 0.13.66 or newer on this computer the machine refuses those reads instead: Changes, Files, Ports, the Browser's start page and the machine's tab say that it restarted (`vps restarted`), and so do Run on's lines for its trackers, flows and issue; what was already shown stays, nothing more is asked of the run that ended, and the window moves to the machine's new run as soon as it has it. The protection needs the machine's cornercase server to be 0.12.212 or newer too, and a machine's tab that opens as the window starts goes without it until it reconnects. With an older cornercase on this computer, or in those cases, everything works as before and a read can still show data from a different run.

## 0.1.93

- **Toasts stay inside the window, however small.** When more toasts come than the window has room for, the newest stay at the bottom, whole, and the older ones wait above them under a `+2 more`, instead of running past the top of the window where they could not be read or closed. A toast that waits shows as soon as there is room, and its seconds count only while it shows, so it does not run out before you see it. A toast too long for the window scrolls inside its card, with its button and ✕ in view.

## 0.1.92

- **What you hand to or type into another machine can no longer reach the wrong pane after its cornercase restarted.** A machine's pane numbers start again when its cornercase restarts, so something sent in the moment before the window noticed could reach whatever pane took that number. Now the machine refuses what comes after the restart, and nothing is typed, pasted or changed there. When you hand a picture, an element, console errors or a note to an agent there from the Browser panel, the window says `vps restarted: nothing was sent`, or `vps restarted after part was sent: hand it again` when a file had already gone to the run that ended. Keys, scrolls and splits in the machine's tab do nothing while it reconnects to the new run, and Run on's login tab is refused the same way. Hand-offs need cornercase 0.13.60 or newer on this computer, the machine's tab and the login tab 0.13.63 or newer; with an older one everything works as before.

## 0.1.91

- **A release that finishes late no longer replaces a newer one as the latest.** If an older version's release is published after a newer one's, the newer one stays the latest release on GitHub, so the Download links and the update the window offers keep pointing at it.

## 0.1.90

- **A shorter rail.** The rail keeps the workspace's panels and the sheets you reach for every day: Search, Issues, Queue and Flows. Usage, Accounts, Machines, Processes, Ports, Worktrees and Plugins moved behind the gear at its foot, with Settings. A click on the gear opens a menu that shows each one's icon and its keys, and the gear is lit while one of them is open. Every shortcut is the same.
- **Keyboard shortcuts is in Help.** The rail's keyboard button went into Help, beside Docs and Report a bug; the shortcut that opens the list from anywhere still does.

## 0.1.89

- **The notices that carry no agent are told.** With cornercase 0.13.39 or newer, the window shows a toast for `cornercase notify`, for what the queue and its routines started, could not start, missed or left behind, for a failed setup, for a flow's agent waiting for your consent, and for a run whose agents closed once its pull request merged. The toast has **Show**, **Open Queue** or **Reopen agents** when it names something to go to, and while the window is in the background a desktop notification says the same (a merged run's toast waits for you instead). No sound plays for them, and while the Queue sheet is open, the queue's toasts are left out, since its rows already show them.

## 0.1.88

- **A flow's run says which stages it has not been through since the work went back.** With cornercase 0.13.59 or newer, once a loop or a step back sends the work to an earlier stage, a run's page, in the Flows sheet and the Flow panel, says in orange which stages have not run since, and its plan rings their numbers in orange until they run. A run that ends without them says so on its page and in its row of the Flows sheet.
- **A run that stopped moving says so.** With cornercase 0.13.62 or newer, a run whose orchestrator has finished its turn while nobody in its team works reads `stopped moving` instead of `running`, on its page and in the Flows sheet's list, once it has stood still for a minute, with how long ago it stopped on its page. It reads `running` again as soon as anyone works.
- **Free a merged run's build folders.** With cornercase 0.13.64 or newer, the start dialog and a run's page have a second box under "Close the agents once the pull request merges", which also deletes the git-ignored build folders of the run's worktrees, such as `target` and `node_modules`, once its agents have closed. The worktrees, their branches and the run's files stay. With an older cornercase the box rests and says which release it needs.
- **A run's page keeps the whole choice.** A run started from a terminal with `--free-builds` showed only its close, and turning the close off and on again dropped the freeing without a word. Each box now changes only itself; turning the close off turns the freeing off too, as cornercase does, and the line under the box says so.

## 0.1.87

- **Update a linked machine's cornercase from where the window says it is older.** Changes, Files, Ports, the Browser and the machine's tab now offer **Update cornercase on vps…** under the line that says the machine runs an older cornercase. It asks first, shows that it runs, and reads the machine again by itself once it is done; a failure says why in cornercase's own words. There is nothing to press when cornercase gives no way to update.
- **A machine that refuses this computer's commands is no longer asked for tunnels every 15 seconds.** Tunnels that are up keep working and can be closed. One that fell waits, nothing new is tunnelled and no program on the machine can ask for one until it is updated, and then they come back by themselves. The status bar's tunnels menu says so under the machine, with the same Update…, and so does the Browser's agents menu.
- **Showing the machine's panels again asks it once.** Picking such a machine's workspace again, or showing one of those panels again, now asks the machine once instead of once per panel.
- **An up tunnel opens in the Browser** even when the machine refuses the commands.
- **The Machines sheet's Update… says it installs the latest release.**

## 0.1.86

- **A docked panel stays inside a narrow window.** When the window is too narrow for the sidebar, the terminal and an open panel side by side, the panel takes the sidebar's place until you close it or widen the window, and the terminal keeps room beside it. Before, the Browser and Flow panels ran past the window's right edge with their ✕ out of sight, and the other panels left the terminal no room. The widths you dragged come back when the window is wide enough again.
- **A flow's page keeps its dots and its divider inside each line.** When the facts under a flow's or a run's name wrap, in the Flows sheet or the Flow panel, no line starts with a lone dot, and when a flow's buttons wrap, the divider before the icon buttons no longer hangs at the end of the first line.

## 0.1.85

- **A tunnel comes back on the local port it had.** With cornercase 0.13.61 or newer on this computer, a tunnel the window brings back keeps its local port, so a tab, a bookmark or a login on `localhost:61011` keeps working. This covers the link dropping, the machine's server restarting and the window starting again; the window now remembers each tunnel's local port beside its port. When that port was taken meanwhile, the tunnel lands on another and a note says where; tabs in the Browser follow it. With an older cornercase nothing changes.
- **A machine's agents can drive this browser.** With cornercase 0.13.61 or newer on this computer and on the machine, the Browser's agents menu has **Open this Chrome to vps…**. It asks first and says plainly that every user and program on the machine could then drive the browser. It then shows the address on the machine and **Tell claude on vps about it**. The status bar counts it, and it closes from there, from the menu, when the machine's link ends, when Chrome stops or when the window quits. It never opens by itself and is not remembered. A window connected to another server does the same through cornercase instead of its own ssh. With an older cornercase on either side, the menu says which side to update.
- **Another program's reverse tunnel no longer shows as one of the window's tunnels.** It was listed in the status bar's menu as a tunnel of the window, with a Close that said "Closed" without closing anything, and Ports marked its port `⇄ elsewhere`. Reverse tunnels the window did not open are now left out.

## 0.1.84

- **Escape no longer closes a docked panel.** In Changes, Files, TODO, Recap, the Browser and Flow, each press closes one thing the panel has open (a menu, the picked element's card, Files' find field, a selection, a file read full screen); once nothing is left, it gives the keys back to the terminal and the panel stays open. Its key, ⌘W while it has the focus, or its ✕ close it.
- **The Browser's menus close on their own with Escape.** The agents, screenshot and device menus closed the whole panel, and the agent chooser closed the picked element's card with it; each now closes alone. So does a TODO's send menu.
- **Escape in a pane reaches the program while the Browser picks an element.** It used to cancel the pick instead, even with the Browser out of sight.
- **Escape in the Browser's address goes on.** It puts back the page's address when you changed it, and otherwise gives the keys back, where it used to keep them.
- **The keys no longer get lost when a panel's field closes.** After Escape or Return in a TODO's edit field, or sending a picked element to an agent, keys and shortcuts did nothing until a click; the panel now keeps them.

## 0.1.83

- **A linked machine's workspace says it waits for the machines list, instead of "no longer listed".** For a moment after the window starts, Changes, Files, Ports, the Browser and the machine's tab said the machine was "no longer listed". They now say they wait for the machines list, ask nothing, and read by themselves as soon as it arrives. Typing an address or opening a tab in the Browser is still refused until then, now saying why.
- **A machine whose cornercase is older than this Mac's says so, and stops being asked.** Changes, Files, Ports and the Browser said the machine "did not answer" (Files showed a parse error) and asked again every 2 seconds for good. They now say which release the machine runs and which this Mac runs, how to update it, and ask again only when something changes there or when you pick its workspace or open the panel again.
- **The card over a machine's tab keeps its text inside it.** A long error line ran past both edges of a narrow pane; every line now wraps inside the card, and a card taller than the pane scrolls.

## 0.1.82

- **Typing a token in Settings stays private on macOS.** While a token's field has the focus and the window is in front, macOS's secure input is on, as in the system's own password fields, so other apps cannot read the keys you type there. Apps that react to keys, such as text expanders, pause meanwhile and work again once you leave the field, close Settings or switch apps.
- **The input method is no longer handed a token.** Dead keys (´ then a letter), ⌥ characters and paste work in a token's field as before. Holding a letter there repeats it instead of opening the accent menu, which would have shown on screen which letter you were typing.

## 0.1.81

- **Shortcuts keep answering while the Browser waits for a linked machine's page.** After you typed an address for a linked machine's workspace and pressed Return, ⇧⌘K, ⌘F and every other shortcut did nothing until the tunnel was up and its page showed (for good if the tunnel failed). They now reach the window all the time: the address keeps the keys while the page is on its way, the page takes them when it shows, and a page that goes away hands them back to the address.
- **A page a link opens in a new tab follows its tunnel too.** When a linked machine's tunnel came back on another local port, the tab you had open moved to it but a page opened from it with a link (target=_blank) stayed on the old, dead port. It now moves with the tunnel.

## 0.1.80

- **Settings' search field shows what you type again.** Since 0.1.73 it showed an empty box: no "Search settings", no letters and no caret, although the search worked.

## 0.1.79

- A linked machine's Browser tabs and its tunnels now close by one rule. The one case that changes: if the machine's link comes back before the window has read your list of machines, which happens only when cornercase is slow to send that list, a tab of the machine's workspace now stays open, as its tunnels do, instead of closing. Nothing else changes in the window.

## 0.1.78

- **A token's field in Settings puts its caret where you type.** The caret, a click, a drag, ⇧← and ⌘A now land on the dots you see, and a token longer than its field scrolls to keep the caret in view. Composing an accented letter with a dead key (´ then a) in it no longer closes the window. Each dot stands for one character as you see it, so an emoji, a flag or an accented letter is one dot.
- **Nothing can be copied out of a token's field.** ⌘C and ⌘X (Ctrl+C and Ctrl+X on Linux and Windows) do nothing there, as in the system's password fields. Deleting by word (⌥⌫, or Ctrl+⌫ on Linux and Windows) takes everything before the caret, and Ctrl+← and Ctrl+→ go to the token's start and end, so neither tells anything about what it holds. Pasting still works.

## 0.1.77

- A script or an agent on another machine can now open a tunnel to this computer with `cornercase tunnel open PORT`, on the window's `--remote` server and on a linked machine, with cornercase 0.13.57 or newer on both. The window holds it as if you had pressed Tunnel: a notice says a program on that machine asked and offers Open, the port is in the status bar's tunnels menu and in Ports, and it comes back next time.
- `cornercase tunnel close PORT` and `tunnel forget PORT` run there close the tunnel here too, without a notice.
- When the window cannot hold a port (it is closing that tunnel, the machine is not linked, or 32 tunnels already go there), the program is told why at once instead of waiting 45 seconds.
- A tunnel that fails to open is no longer tried again, with the same error, each time the window or the machine connects: press Tunnel again once the cause is fixed.
- With an older cornercase on either side tunnels work as before, and the tunnels menu says which computer needs 0.13.57 for a program to ask.

## 0.1.76

- **The Flows sheet fits a narrow window.** When the window is too narrow for the list of runs and flows beside a page wide enough for its plan (under about 1,050 px), the sheet shows the page alone, with **‹ Runs and flows** above it to go back to the list; in a wider window the list narrows first. A plan still wider than its place now scrolls sideways instead of being cut off, in the Flows sheet, the Flow panel and the flow editor: swipe sideways, hold Shift while you scroll, or use the ‹ › beside its title, and scrolling up and down still moves the page. Role names such as `orchestrator` no longer break in the middle in the Roles card.
- **Long texts stay on a plugin's card.** When a plugin's window processes stop, the card says why on a line of its own that wraps, with the rest of a very long line in its tooltip. A long action title, service name or version ends in "…" at the card's edge, whole in its tooltip.

## 0.1.75

- With a linked machine's workspace picked, the Browser panel follows it: its tabs, its start page with that workspace's dev servers, and its address. Open on the Ports sheet's row, the card on the start page, the status bar's tunnels menu and its notice open the machine's port in the Browser through a tunnel, never this computer's port of the same number. The first new web port of that workspace opens by itself, as on another server. Leaving the machine's workspace brings your own workspace's tabs back.
- A web address in a machine's terminal tab is underlined, previewed and opened; a `localhost` address there is that machine's and opens in the Browser through its tunnel. An address typed in the panel goes through the tunnel when the workspace lists that port, and otherwise opens this computer's and says so.
- A page opened through a tunnel follows it to another local port when the tunnel comes back on one, and a tunnel comes back after its server restarts instead of being forgotten, and a machine's tabs close when it is removed, pointed elsewhere, refused or its workspace closes.
- With an older cornercase on either side the start page says which one needs 0.13.50, and offers nothing that would half-work. A picked element, a screenshot or the console's errors can be handed to the agents of the machine's workspace, and its pages reload when they finish, as for your own workspace. Agents on a machine cannot drive this browser yet; the agents menu says so.

## 0.1.74

- In the Files viewer, the Changes diff and a queued run's Text view, a selection that runs onto a later line now shows the line breaks it holds: a short mark after the line's last character, as text fields draw it. A selection from the end of a line to the start of the next no longer looks empty, and an empty line shows the same mark.

## 0.1.73

- Renaming a tab or a sidebar row in place keeps a long name inside its field: the field shows the end of the name with the caret, ⌘← (Home on Linux and Windows) shows its start, and nothing is drawn over the tabs or rows beside it. Every one-line field does the same with a long text, so the Plugins sheet's Install field no longer runs under its buttons in a narrow window.
- Dragging a tab or a sidebar row with a long name shows it on a short chip ending in "…" instead of a line as wide as the window.
- In a narrow window long tab names are cut shorter, so the shown tab's `+N` and ✕ stay in view.

## 0.1.72

- **A linked machine's dev servers, here.** With a machine's workspace picked, Ports (⇧⌘O, or **Ports…** in its menu) lists what listens there, and **Every port** lists the whole machine. **Stop** works there too and names the machine. With cornercase 0.13.50 or newer on this computer and on the machine, **Tunnel** forwards a port to this computer through cornercase: the row shows the local port, Copy and the system browser's icon use it, and the window says which port it took when the same one is busy here. The status bar counts the tunnels (`⇄2`) and its menu lists them under each machine. They end when the window closes or connects elsewhere, or the machine is removed, and come back when the machine links again. With an older cornercase on either side the ports still list and a line above them says which one needs 0.13.50.
- The Browser panel does not open a machine's pages yet, and a program on the machine cannot ask for a tunnel here (usecornercase/cornercase-terminal#776).

## 0.1.71

- In the Files viewer and the Changes diff, a selection that ends at the start of a line now copies the line break before it, as the Queue's run detail and text editors do.

## 0.1.70

- **Long names and labels stay in their place in the tab bar, a flow's page, the Plugins sheet and Settings' import.** A tab with a long name, such as a routine's run named after its whole prompt, ends it in "…" so the tab stays short; rest the pointer on the name to read it whole. On a flow's page, a role's long arguments or variable names end in "…" at the card's edge, and a long loop label ends in "…" in the plan, in a message and in a run's progress, with its count still after it; both read whole in a tooltip. The Plugins sheet ends a long plugin name or id in "…" and keeps the switch and the on or off chip in view. In a narrow window, Settings' import shows each change's values under its name instead of breaking their words.

## 0.1.69

- **See what a queued agent did.** In the Queue, click a started entry whose pane is gone, a routine's run whose workspace was removed, or a run that failed or was missed, or press the message icon on a run that kept a result: a page beside the list shows when it was scheduled, started and finished, its agent, branch and pull request, and the agent's last message. Conversation loads the newest 1,000 messages, prompts and replies, and says when earlier ones are left out. Text shows it as plain text, so you can select any part and copy it with ⌘C; Copy takes all of it. The page updates by itself when the agent finishes another turn.
- It needs cornercase 0.13.51 or newer; with an older one the Queue works as before.

## 0.1.68

- **A dev server on another machine opens through cornercase's own tunnel.** With the window on another server (`--remote` or ⇧⌘K) and cornercase 0.13.50 or newer on both computers, Tunnel on a port's row in Ports, or opening the port in the Browser panel, holds the tunnel with `cornercase tunnel hold`: `cornercase tunnels` lists it, a script there can close it, and the window says which port it took on this computer when the same one is taken here. The status bar shows how many tunnels the window holds (`devbox ⇄2`); a click lists them, with Open in the Browser, Copy, Close and Forget. They end when the window closes or connects elsewhere, and come back when it connects to that machine again.
- With an older cornercase on either side, the Browser panel opens its own tunnels as before, and Ports and the Browser say what 0.13.50 adds and where.
- A program on that machine cannot ask this window for a tunnel yet (`cornercase tunnel open`): it waits on usecornercase/cornercase-terminal#776, which the tunnels' menu names.
- Connecting to another server now also ends the Browser panel's own tunnels to the server it left.

## 0.1.67

- **Long names stay inside Settings' import, a flow's roles and its messages, and context menus.** Importing a setup wraps a long file name onto more lines, with how many settings would change beside it, or under it when both do not fit, instead of running past the card. A flow's page and its editor wrap a long role name; a run's messages end it in "…", whole when you rest the pointer on it. A context menu ends a long entry in "…" at its edge, such as a group's name in Move to group or a plugin's name, and keeps a submenu's arrow and a chosen entry's tick in view.

## 0.1.65

- **Long names stay inside the Worktrees sheet and Icon and colour.** A worktree whose project or branch name is too long for its row now ends it in "…" where its marks begin, so the marks, the age and the size stay in view; rest the pointer on the name to read it whole, and the folder under it still shows in full. When the sheet shows one project's worktrees, the line naming the project wraps a long name instead of pushing Show every worktree out of view. Icon and colour wraps a long group name onto more lines instead of running past the dialog's edge, and Settings › Projects ends a long folder name in "…", whole in its tooltip, so its chips stay in view.

## 0.1.64

- **A failed update says so.** When Install fails, for cornercase or for this window, a toast names the program and why, with Details to open its update dialog, even if you closed the dialog while it ran; if the window was behind, the toast waits until you come back. When cornercase cannot update itself (Homebrew, a folder it cannot write), it now shows the command cornercase printed instead of `failed`.
- **An install is checked before it is called installed.** After `cornercase update` finishes, the window asks the `cornercase` it runs for its version, and says so when it is still the old one. On another machine it cannot check yet and says so ([usecornercase/cornercase-terminal#775](https://github.com/usecornercase/cornercase-terminal/issues/775)).
- **After a restart, the window says whether it took**: `cornercase is now 0.13.50`, or the version the server came back on, with the `cornercase` this window runs. After this window's own update, its next start says `cornercase-gpui is now …`, or which version started instead and from where, even if you opened another copy yourself.
- The status bar's tooltip on the connection now names this window's version.

## 0.1.63

- **A long branch name stays inside the question before removing a worktree.** Also delete the branch now wraps a long name onto more lines, as the question's title and lines already did, instead of running past the dialog's edge, so you can read the whole name before you answer. Other checkboxes wrap a long label the same way where their row has a width to fit it in.

## 0.1.62

- **An open panel costs much less while agents work.** The Changes, Files, TODO, Recap and Flow panels are now kept from one frame to the next unless something they show changed, as the sidebar, the tabs and the status bar already are. On a bench of 22 agents with 5 working, at 1512×912, a frame drawn to turn the orbits with the panel open went from 5.7 to 1.9 ms with Changes, 3.3 to 1.7 ms with Files, 4.4 to 2.1 ms with TODO, 2.5 to 1.7 ms with Recap and 4.0 to 2.1 ms with Flow, and the window went from 18.6 to 8.4 %, 12.6 to 7.7 %, 15.6 to 8.2 %, 9.4 to 7.2 % and 14.4 to 9.1 % of a core. One of the targets set before measuring was missed: an open panel still adds 0.5 to 0.9 ms to such a frame, more than the 10 % aimed at. The Browser panel is not kept yet.
- The Flow panel's times (5s, 2m) now count up every second while it shows a run, also when no agent is working.

## 0.1.61

- **The window costs less again while agents work.** The panel icons on the left, the tabs above the panes and the status bar are now kept from one frame to the next unless something they show changed, as the sidebar has been since 0.1.58, and the working orbits in the tabs are drawn over them. On a bench of 22 agents with 5 working, at 1512×912, a frame drawn to turn the orbits went from 1.35 to 0.75 ms with seven tabs on top (1.0 to 0.8 ms with two), and the window from 6.2 to 4.4 % of a core (5.5 to 4.6 %).
- A working tab scrolled out of sight in the tab bar no longer keeps the window drawing its orbit.

## 0.1.60

- **A flow can close its agents once its pull request merges.** Tick Close the agents once the pull request merges when you start it, or on its page in the Flows sheet or the Flow panel while it runs. Once the pull request has merged and none of its agents has worked for 3 minutes, they close as Close agents does: nothing is removed, and Reopen agents, on its page or in the workspace's menu, brings them back. A flow that leaves the commits opens no pull request, so it does not offer it.
- It needs cornercase 0.13.33 or newer; with an older one the choice rests with a line saying so. A flow started on another machine needs it there too, and the message after the start says whether that machine took the choice.

## 0.1.58

- **The window costs less while agents work.** The sidebar is kept from one frame to the next unless something it shows changed, and the working orbits are drawn over it. On a bench of 22 agents with 5 working, at 1512×912, the window went from 12.7 % to 5.9 % of a core (a frame from 3.9 to 1.2 ms), and from 15.5 % to 7.7 % while an output scrolls in the terminal.
- A row's buttons (⋯, +, ✕) are now made only while the pointer is over it, so after a scroll with the pointer still they show once the pointer moves.

## 0.1.57

- **Folding a machine's agent never acts on a server that restarted.** With cornercase 0.13.32 or newer on this computer, the arrow and Collapse/Expand on a machine's agent in the agents section tell that machine which run of its cornercase they were pressed on. If it restarted on the way, nothing is folded or unfolded and the window says `vps restarted: nothing was sent`. With an older cornercase here, folding works as before.
- **A pane dropped where it changes nothing goes back at once.** Dropping a pane on a place that leaves its tab's layout as it was, on this computer or on a machine's tab, flies it back as soon as cornercase answers, instead of after a second and a half.

## 0.1.56

- **Edit a flow in a form that follows its plan, with the plan beside it.** New and Edit read in the plan's order: what the flow is, the orchestrator, each stage with its roles, then what happens when the work is done. Every role is a row with its agent and what it may do. A click opens it, one at a time, and so does a click on its box in the plan. The plan stays beside the form when the window is about 1,220 px wide or more and the plan fits beside it; otherwise Form and Plan switch between them.
- **No more typing role names into stages.** A role's Works in moves it to another stage or a new one, and a stage goes when its last role does. Add a role beside and Add a stage add a role and open it.
- **Loops read as a sentence**: if it reports problems, go back to stage 1 at most 3 times, with the stage picked among the earlier ones and the times stepped. Add a loop back starts from cornercase's own.
- **The check stays in view.** The header says Checking…, Ready to save or how many problems there are, the problems are listed under it, and Save waits while the finished check lists problems. It does not wait while the check is still running or if the check could not run.
- A flow whose stages and roles do not match opens with them put right and says what changed; Cancel asks before dropping that.
- Notes for the orchestrator, and a role's arguments and variables, wait behind a button until used. The orchestrator no longer shows a name to edit, since cornercase always calls it orchestrator.

## 0.1.55

- **Move panes on another machine's tab.** Drag a pane by its handle, or with the right button (with Shift when the program in it reads the mouse), onto another pane, or use Move pane in its menu. If that machine's cornercase restarted in the meantime, nothing moves and the window says so.
- **Mark a machine's agent for review, and switch its account.** On a machine's tab, ⌘R and the pane's menu mark the agent for review, or as reviewed, and Switch account restarts it on another of that machine's own accounts, its own login included.
- **View context on a machine's tab checks which run it reads.** If that machine's cornercase restarted since, the read is refused instead of reading another agent.
- These need cornercase 0.13.30 or newer on this computer. With an older one, the menu's entries rest with a line saying so, and View context reads as before.

## 0.1.54

- **A machine's tab keeps no more than it shows.** Measured over a long session on another machine (its tabs visited hundreds of times, long output, the link cut and back, its cornercase restarted), the window's memory stays flat. A frame that names rows past a pane is no longer held: the window asks for a whole one instead, as cornercase's own window refuses such frames.

## 0.1.53

- **On Windows, plugins' window processes now end with the window when it crashes.** If the window crashed or was ended from Task Manager, `cornercase plugin windows` and the processes your plugins run beside the window kept running, with nothing left to stop them. Windows now ends them with the window, as already happened on macOS and Linux. Quitting stops them as before. If Windows does not allow it, the window says so once.

## 0.1.51

- **The window says when another machine runs an older cornercase, and updates it.** Connecting to a machine whose cornercase is older than this computer's, with `--remote` or ⇧⌘K, now shows a page with both releases, instead of "Lost cornercase" with cornercase's raw message and a retry that could not succeed. **Update cornercase on vps…** asks first, runs the update cornercase names from here and connects again. If that machine's server still runs the old release, **Restart cornercase on vps…** restarts it, after saying that every program in its terminals stops, or you can connect without restarting. This needs cornercase 0.13.23 or newer on this computer.
- **A connection that never came up no longer reads "Lost".** When the window cannot connect at all, it says "Could not connect to cornercase on vps" with the reason, without cornercase's `cornercase start-server: Error:` in front. "Lost" is kept for a link that dropped.
- **Update an old cornercase from the window.** When this computer's cornercase is older than the window needs, its page offers **Update cornercase…**, which asks first, runs `cornercase update` and tries again. When cornercase cannot update itself (Homebrew, a folder it cannot write), the page shows what it says to run.

## 0.1.50

- **Start an agent in default while settings choose another mode.** An issue's Start now offers **default** (no mode arguments) like any other mode when settings choose one such as plan, and the agent starts without it, on this computer and on a machine. It needs cornercase 0.13.28 or newer wherever the agent starts: with an older one, default rests as before, and the line under it says which version offers it and which one runs.
- **Schedule in default too.** Schedule on an issue and the Queue's form send default the same way with cornercase 0.13.28 or newer. With an older cornercase, where it meant the mode settings chose, the Queue's form now rests it with the same line. **as in settings**, which the form starts on, schedules as before.

## 0.1.49

- **Close an agent on another machine's tab.** Right click a pane where an agent runs on one of your machines and choose Close agent…: as here, it first asks that machine what would stop, the agent's tab and the tabs of the agents it started, and what keeps running elsewhere, naming the machine. If that machine's cornercase restarted in the meantime, nothing is closed and it says so.
- **See what fills its context.** View context, in the same menu, reads that agent's context on its machine, without typing into the agent or spending tokens.
- **Switch account waits on cornercase.** On a machine's pane whose agent runs on an account, Switch account shows with a line saying what cornercase still needs for it.

## 0.1.48

- **macOS notifications come from cornercase, not Script Editor.** The downloaded app now posts its desktop notifications in its own name and with its own icon, and System Settings › Notifications lists cornercase on its own, so you can allow, silence or style them there without touching other apps' notifications.
- **macOS asks first, when one is due.** The first time an agent's notice would show a notification, macOS asks whether cornercase may notify you, never when the app opens. If you don't allow them, a toast says where to turn them on, or how to turn the notifications off in cornercase, the next time you come back to the window.
- **A click goes to the agent.** Clicking a notification brings the window forward on the agent's tab, as the toast's Go does, an agent's on one of your machines too. The notification plays no sound of its own: the cue plays as before.
- **A sound or notification that fails now tells you when you come back.** If a sound or a desktop notification fails while the window is behind (on any system), its error toast waits until you return to the window, instead of showing and expiring while you are away. It is still told once per run.
- A build from source, which runs without the app bundle, still notifies through Script Editor.

## 0.1.47

- **Choose the mode on another machine.** Starting an agent on an issue with **Run on** set to a machine now offers that machine's own modes, as its settings list them, with the one it chose already picked. The Mode used to be hidden there. While the machine is asked, or when it cannot answer, the agent starts in the machine's own choice, as before, and the form says why.
- **See what the machine makes of the issue.** The form now shows the prompt that machine's template makes for the issue, and fills the branch with the name it gives it. **Start a flow** on a machine fills the task and the branch with that machine's too. Leave them and the machine uses its own; whatever you type goes as typed.
- **default no longer fails at Start.** While another mode is chosen in settings, cornercase does not start an agent in **default** (no mode arguments), so that choice now rests with a line saying what it waits for, here and on a machine, instead of failing when you press Start.

## 0.1.46

- **Select with the keyboard in the Changes diff.** Click in the Changes panel, then ⇧← ⇧→ select a character more or less and ⇧↑ ⇧↓ a line (Shift with the arrows on Linux and Windows), as in the Files viewer. The selection goes on across hunks and open gaps, over removed and added lines in the order they show, and with nothing selected it starts from the top of what the diff shows. Lines picked by their numbers grow and shrink by whole lines, and the view follows the end you move.
- **It works like a selection made with the mouse.** Copy, Ask agent and Open float beside it, ⌘C copies it and Esc clears it, also on a machine's workspace, where Copy is the one offered. In the terminal and in the filter field the keys do what they did before.

## 0.1.45

- **Close a pane or a tab on another machine's tab.** ⌘W closes the pane and ⇧⌘W the tab you see from a machine, as they do here: a shell closes at once, and a pane or tab running an agent asks first, naming the machine. If that machine's cornercase restarted in the meantime, nothing is closed and a toast says so.
- **A right click on a machine's pane opens its menu**: copy, paste, split, copy its path and close it. Marking an agent for review and moving a pane there show in the menu with what cornercase still needs for them, and ⌘R says the same.

## 0.1.44

- **Select with the keyboard in an open file.** Click in the Files viewer, then ⇧← ⇧→ select a character more or less and ⇧↑ ⇧↓ a line (Shift with the arrows on Linux and Windows). They go on from the end of what you selected, or with nothing selected from the top of what the viewer shows. Lines picked by their numbers grow and shrink by whole lines, and the view follows the end you move.
- **It works like a selection made with the mouse.** Open, Ask agent and Copy float beside it, ⌘C copies it, Esc clears it, and it stays when the file changes; on Linux it also fills the primary selection. In the terminal and in text fields the keys do what they did before.

## 0.1.43

- **Changes and Files say when a machine's link tries again.** While the link to a machine is down, the strip at the top of both panels counts down to the next try, `vps unreachable · reconnecting in 4 s`, as the machine's card and the Machines sheet do, and says `reconnecting…` while the try runs.

## 0.1.42

- **Remove worktree… can delete the branch too.** A worktree's Remove worktree…, in its menu in the sidebar, now asks what the Worktrees sheet asks about that folder: what cornercase finds there (files changed, commits not pushed, a lock, the programs that would stop, an agent at work among them, the teardown), with an **Also delete the branch** box, off by default. Ticked, it says in red which commits the branch would lose. The button says what it will do (Remove, Remove anyway, Unlock and remove) instead of asking you to tick each risk. The default branch and the main checkout's are never deleted.
- **A toast says what went:** the worktree and its branch, or why the branch was kept, a teardown that failed, or a folder that changed while you were asked, which is left as it was.
- **The same on your other machines.** The ✕ of a worktree on a machine in your sidebar asks the same question about that machine's folder, and can delete its branch there too.

## 0.1.41

- **The window opens where you left it.** Its size, its place on your displays and whether it was maximised or full screen come back at every launch, and after an update's restart. If that display is gone, or the place would be off screen, it opens centred as before. On Linux it keeps its size and state, and your desktop places it.
- **The sidebar and the docked panels keep their widths.** The widths you drag the sidebar to (or its two columns), Changes, Files, TODO and Recap, the Browser and the Flow panel are there at the next launch. A double click on the edge brings back the default. In a window too narrow for them, the terminal keeps its room first, and your widths come back at a later launch in a window wide enough for them.

## 0.1.40

- **Prompts take several lines.** In the Queue's form, Start a flow and Start an agent (⌘G), Enter now starts a new line instead of scheduling or starting the agent on half a prompt. ⌘Enter (Ctrl+Enter on Linux and Windows) or the form's button sends it, as the line under the field says. The field starts three lines high, grows to twelve, then scrolls, and a paste keeps its lines. The other fields (times, branches, names, an issue's key) still send on Enter.
- **An issue's task keeps its lines.** Start a flow on an issue fills the task from Settings' prompt template with its line breaks, where they used to become spaces.
- **A prompt may start with a dash.** Schedule and Start an agent no longer refuse a prompt that starts with `-`, such as a list.

## 0.1.39

- **Choose the shell new panes start.** With cornercase 0.13.21 or newer, Settings › UI › shell lists the shells found on the computer cornercase runs on: open the list with its arrow or ↓, and choosing one saves it. Or type any program (a full path, one starting with `~/`, or a name on the `PATH`) and press Enter; cornercase says why when it cannot use it. `default` brings back your usual shell. Shell arguments takes options such as `-l` or `--login`, and changing the shell clears them. New tabs, splits and workspaces start it; panes already open keep theirs.
- **A setting cornercase warns about shows in red**, with its note: a chosen shell that can no longer start (new panes start the default meanwhile), an issue branch template GitLab will not close issues from, or a prefix key that clashes.

## 0.1.38

- **Themes.** Settings › Appearance changes how the window looks: eleven themes, each shown as a small preview, apply with a click, to the window and to its terminals, so Claude Code, Neovim and delta pick a matching look.
- **Make one yours.** Click any colour for a picker. Text that would be hard to read says so, and Fix makes it readable. Hold Peek to see the window behind Settings. Sliders set how see-through the glass, the panes, the cards and the dimming are, and corners can be compact or round.
- **Light and dark.** cornercase light is new, and the window can follow the system, with a theme for each.
- **Share a theme.** Save it to a file, copy it as JSON, or import one. Your themes are files beside the window's settings, and editing one in an editor redraws the window.

## 0.1.37

- **Update notes read as formatted text.** The update dialogs, for cornercase and for this app, now show what changed with its bold, `code`, links, lists and headings, as cornercase's own window does, instead of the raw Markdown with its `**` and backticks. A link in the notes opens in the browser.

## 0.1.36

- **The app updates itself on macOS too.** Install in its update dialog now downloads the release, checks it was signed by cornercase's developer and puts it in place of `cornercase.app`; Restart opens the new version on the same tab, and your terminals and agents keep running. No more opening the DMG and dragging the app to Applications. If the app sits in a folder it cannot write, the dialog still offers the download.
- **Each update says what it updates.** The status bar now reads `↑ cornercase 0.13.19` for cornercase and `↑ cornercase-gpui 0.1.36` for this app, instead of `↑ 0.13.19` and `↑ window 0.1.36`, and so do their installing and restart chips and dialogs.
- **Updating cornercase with Homebrew no longer leaves the update showing.** After `brew upgrade cornercase`, or any install the server did not make itself, the chip turns into `↻ restart cornercase for 0.13.19` within seconds, since the new version is already on disk and only the restart is left. This works for the server on this computer; one on another machine keeps showing the update until it restarts.

## 0.1.35

- **A hunk's Copy keeps tabs.** A hunk copied in the Changes panel now has the file's own tabs, so a Makefile's hunk applies. `patch` takes it as copied; `git apply` takes it once `--- a/FILE` and `+++ b/FILE` go above it, since it refuses any hunk with no file header. A hunk of a CRLF file, or one on a last line with no newline, still does not apply.
- **Free builds no longer gives up in silence.** If the window went behind others while the builds were measured, the question now opens anyway, and with no window to ask in, a message says nothing was freed.
- **The window names more of what waits on cornercase**, in a muted line where you would look for it: managing plugins on another machine in the Plugins sheet, logging in on a signed-out account's row, which agents can remove their workspace under a routine's cleanup box, picking an agent, model and effort in the flow editor, and the machines cornercase's own window has reached in the Connect dialog.

## 0.1.34

- **The agents section lists a machine's agents too.** With the section on, each linked machine's agents are rows, tagged with the machine, after the agents of the project they share with you, and those of a project only on the machine come last. A child sits under the agent that started it on that machine. While the link is down the rows stay, dimmed, and say when they were last seen.
- **A click shows that agent's tab**, live, as a click on its tab row does. Nothing moves on the machine.
- **Folding one folds it on the machine**, with its arrow or Collapse and Expand in its menu, so the machine's own window shows the same. A folded row says how many it hides and whether one of them needs you. If the machine fell, restarted or no longer has that agent, a message says so and nothing is sent.

## 0.1.33

- **Run setup, in a worktree's menu.** It runs the project's setup again in a new tab, to retry after a fix, and the menu offers it when cornercase's own does: on a worktree of a project with a setup that isn't already running it. The status bar says it is running, and a setup that fails says so with its exit status.
- **Import a VS Code workspace.** Import VS Code workspace…, in the Projects `+` and in a group's menu, turns a `.code-workspace` file into a group with each folder as a project, or puts them in that group. A message says how many went in, and how many folders were not found or could not open. On a server on another machine it asks for the file's path there.
- **Adding a project to a group takes one step**, so a failure can't leave it outside the group. A file picker that cannot open now says why instead of doing nothing.

## 0.1.32

- **Starting an agent no longer waits on its folder question.** The new tab opens at once, from `+`, ⌘G, a row's Start agent here and an issue's Start, and if the agent asks whether to trust the folder you answer it right there. Until now, from `+`, ⌘G or a row, what you typed never reached that question, and Starting an agent… stayed in the status bar.
- **Starting work on an issue stays in its form until the tab opens.** The button says Starting… while the issue is read and the worktree made, then the form and the sheet close on the new tab. If the start is refused, the form stays with what you typed. The message now says `claude is starting on #7`, since what happens next shows in the tab.

## 0.1.31

- **Pair a phone from Settings › Remote.** Paired browsers, Telegram phone and Discord phone each have a button that opens a dialog with a QR code to scan, the address under it to copy or open, and what to do next, in cornercase's own words. Closing the dialog drops the code. Once the phone connects, the dialog closes and says so, and the row shows the chat's name.
- **When it cannot pair, the dialog says why**: remote access is off, Tailscale is not ready, or the bot's token is missing, with `Try again` once that is fixed.
- **Pick the server of the Discord forum in Settings › Remote.** When the bot is in several of your servers, they are listed under the forum's line: click one, and the forum is made there.
- This works on another machine's server too, with `--remote`.

## 0.1.30

- **A plugin's button now acts on what this window shows.** Its action gets the project, workspace, tab and folder you are looking at here, not those of cornercase's own window, and a popup opens here without that window, at a size taken from this one. Over a machine's tab a button acts on your tab behind it, and its tooltip says so; a popup goes back to that tab.
- **What a plugin keeps running beside a window now runs beside this one.** The processes plugins declare as `[[window]]` run while the window is on this computer: they stop when it closes or moves to another server, and start again when it comes back. A machine's tab does not count as leaving. Each plugin's card shows them: running with their pid, or stopped with the seconds until they start again.

## 0.1.29

- **A machine whose link dropped says when it tries again.** Its card, its row in the Machines sheet and the tabs of its agents in the sidebar count down, `reconnecting in 4 s`, and say `reconnecting…` while the try runs. When only you can fix it, such as cornercase missing there, it says why instead of promising a try.
- **Closing or renaming a workspace on a machine can no longer hit the wrong one.** If the server there restarted while the action was on its way, it refuses and nothing changes: `vps restarted: nothing was sent`. The same goes for removing a worktree there.

## 0.1.28

- **A Recap's link finds its conversation wherever it went.** After a restart, or after closing an agent and reopening it, a link goes to the pane that holds that conversation now, where it used to stop at the workspace with a note that it could not look. A conversation that is really gone takes you to its workspace or its project, and if that is closed too, it says so.
- **Accounts show up by themselves.** An account added or removed from a shell, by another window or by a program shows within a second in the Accounts sheet, on the panes and in the forms that start agents, with no click and no need to come back to the window.

## 0.1.27

- **The Worktrees sheet removes any worktree on disk.** An open workspace, a closed project's worktree with its teardown, an entry whose folder is gone, a folder whose repository is gone or that git no longer knows: every row can be ticked and removed now.
- **It looks again before it asks.** Remove checks the rows first and then says what is at stake for each one: uncommitted files, programs working in it, commits not pushed, a lock, a teardown. The button says what it will do, such as `Remove anyway` or `Unlock and remove`, and only the folders you were warned about are forced, so one that changes after you were asked stays where it is and the sheet tells you.
- **Also delete the branch.** Tick it in the question to delete the branches too. Commits that would be lost show in red first. The default branch and the main checkout's are never deleted.
- **It says what happened, by name.** Removing runs in the background, each row leaving as it goes, and one message at the end names what went, a branch that was kept, a teardown that failed and a folder that could not be removed.

## 0.1.26

- **Starting an agent on a machine shows its tab at once.** The dialog closes as soon as the tab is open there, even while the agent asks to trust the folder, so you answer it in that tab. The window no longer guesses which new tab is the one it started.
- **Clone on a machine can bring the files git ignores.** The Clone form lists this project's git-ignored files, such as `.env`, with their sizes, and copies the ones you tick into the new clone with their permissions. Nothing is ticked at first. A file over 1 MiB is shown but cannot be copied, and a clone takes 8 MiB in all. **Skip files** clones without them. If the machine could not write one, the toast names it and says why. On Windows the form says these files stay behind, as cornercase does not read them there yet.

## 0.1.25

- **A message held for you can be sent or left to wait from its pane.** When a script or another agent sends a message to the pane you are typing in, the pane's card now says who sent it, as in `1 message waiting from claude (pane 9) · goes after yours`, with two buttons: ` send now ` and ` wait turn `, which then reads as chosen. They work on a machine's tab too, and clicking them leaves your keyboard in the pane.
- **` send now ` takes your unsent line with it.** cornercase sends the message after what you have typed and presses Enter, so the two go as one line. The card says so while you have a line in progress. Keeping it back waits on cornercase (usecornercase/cornercase-terminal#708).

## 0.1.24

- **Copying from Changes keeps tabs.** A selection copied in the Changes panel now has the file's own tabs, on this computer and on a machine's workspace, so a Makefile rule or a Go line pastes as it was. A part of a line selected by characters copies the characters you see, each tab as one tab. A hunk's Copy still writes four spaces.
- **Usage opens on numbers.** The stats of a machine or of `all` show the last numbers at once and then the fresh ones, instead of a spinner while the slowest machine answers. A machine with no numbers yet is left out of `all`'s sum and says `not read yet`.

## 0.1.23

- **This window now needs cornercase 0.13.19 or newer.** That release has the commands that let it do what only cornercase's own window could: pairing a phone, removing any worktree, running a worktree's setup again, importing a VS Code workspace, a plugin's window processes, sending a held message now and more. The next versions of the window turn them on. If yours is older, the window says so and how to update it.

## 0.1.22

- **Changes and Files read a machine's workspace.** With a machine's workspace picked in the sidebar, these two panels show what is on that machine, and say `on vps` at the top. Changes follows its diff live in Uncommitted, Commits and All, with the filter, the gaps and selecting and copying lines. Files browses its tree, opens its files, searches names and text, and ⇧⌘P finds a file there. Nothing on your computer is read for them, even where the same path exists here. A window connected to another server can't reach that server's machines: the panels say so and read nothing.
- **They only read.** Staging, discarding, marking viewed, choosing the base, Ask agent and opening in an editor are not offered on a machine's workspace. Every project stays on the server this window is on, and says which.
- **When the machine goes down** the panels keep what they show and say `vps unreachable · reconnecting…`; opening another file there sends nothing and tells you so, and they pick up by themselves when the link is back. If the server there restarted, they start over, since what they showed may no longer be that workspace.

## 0.1.21

- The macOS release no longer fails when Apple's service drops the connection while it confirms the notarization: it asks again. Nothing changes in the window. Releases that failed this way only delayed their notes, which show here with the next one.

## 0.1.20

- **Run an issue, a flow or a workspace on another machine.** An issue's Start, Start a flow and New workspace have a **Run on** row once you list a machine: this computer, then each machine, with why one that is down cannot be picked. The choice lasts while the dialog is open, and a project needs a git remote to run elsewhere, since that is how the same project is found there.
- **The window asks the machine first.** Picking a machine reads its accounts, which agents it has, its trackers and its flows, and says so while it asks. The account row lists that machine's accounts, Start a flow lists its flows, a tracker it can't reach is named, and an agent that isn't installed or logged in there says so and offers a tab there to fix it. Schedule is hidden: the queue starts work on this computer only.
- **Clone a project there.** When the machine has no clone of the project, Start opens **Clone shop on vps**, with the address, which you can edit, and the folder there. The clone runs on its own while you go back to the dialog, and a toast says how it went. It copies no git-ignored files such as `.env` yet: that needs usecornercase/cornercase-terminal#678.
- **What started is selected here** as soon as the machine lists it, without moving cornercase's own window, also while an agent waits for its trust question to be answered. A flow on a machine is followed through its tab, since the run page reads this computer's runs. Every failure is a toast with what the machine or `ssh` said, and the dialog stays open.

## 0.1.19

- **A machine's tab, live, in this window.** A click on a machine's workspace or tab now draws it as it is there, splits included, and it takes your keys and pastes, the wheel, selecting and dragging its dividers. What you select lands on this computer's clipboard, and so does what a program there copies. Its bell flashes here. The tab bar shows that workspace's tabs, and your sidebar and panels stay live beside it.
- **It stays out of the way of what runs there.** The panes take this window's size while you look at them and give it back when you leave. Programs there are told this window's colours while one of its tabs shows, and those are taken back when you leave. Typing costs one process, as on a tab here.
- **When the link drops, nothing you type goes astray.** The last frame stays, dimmed, under a card that says so and when it tries again. Nothing typed is sent or kept, and a toast says so. It comes back by itself, and if the server there restarted it finds the workspace again by its folder. A workspace closed there takes you back to your tab with a note.
- A click on a path, opening links and pictures do not work on a machine's tab yet: they show nothing rather than open a file here by mistake. Closing panes and tabs there is not offered yet, and a window connected to another server says a machine's tab needs it on this computer.

## 0.1.18

- **Files shows what changed.** The tree's rows end in git's letter, in the colours of the Changes panel, for a changed file and for a folder holding one. In an open file the margin marks added lines in green, changed ones in blue and where lines were removed in red; a click on a mark shows the old lines, and another hides them.
- **Long lines wrap in the Files viewer**, as they already did in the Changes diff, so you can read one whole in a narrow panel, with its number on the first row. Selecting and finding work across the rows. A button in the viewer and on the diff's open file cuts them at the edge instead, and the window remembers your choice. A line of more than about 100 rows, such as a minified bundle, ends in `…`; Copy and Open give the rest.
- **Read a file full screen.** A button in the viewer's title gives the file the terminal's area and the dock's. The same button or Esc puts it back, and your programs keep their size. Ask agent and switching tabs put it back too.

## 0.1.17

- **Tabs past the edge can be reached.** When a workspace has more tabs than the bar holds, `‹` and `›` appear at its ends, the wheel scrolls it, and the tab you are on stays in view.
- **`↓ n more`.** A pane scrolled up says how many lines are below it. A click on it goes back to the bottom.
- **A message that waits for you says so.** When a script or another agent sends a message to the pane you are typing in, cornercase holds it until you are done. The pane's card now reads `1 message waiting · goes after yours`. Send now and Wait turn wait on cornercase (usecornercase/cornercase-terminal#676), and the card says that too.
- **New keys to get around**: ⌘J and ⇧⌘J go to the next and previous workspace, ⌘Y and ⇧⌘Y to the next and previous project, ⌘B to the agent that needs you, and ⌘R marks the agent in the pane for review, or as reviewed. On Linux and Windows ⌘ is Ctrl+Shift and ⇧⌘ is Ctrl+Alt+Shift.
- A tab reads `Opus 5.5 · compacted` after its conversation was compacted, and with Settings › UI › memory on it ends with the memory its panes use.
- The rail counts the changed files on Changes' icon and puts a dot on TODO's while items wait.
- The window now follows Settings › UI's model, context, counts, TODO dot and inactive panes, as cornercase's own does.

## 0.1.16

- **Choose the account an agent starts on.** Once an agent has more than one login, whatever starts it offers a dropdown of its accounts: an issue's Start and Schedule, the Agent button, the Queue's form and Start a flow, one for each agent of the team. It rests on the account in use, named as such; pick another and it applies to that start only. A queued entry you leave alone takes whichever account is in use when it starts, and one whose account has since been removed says so rather than moving to another. If you never pick, nothing changes, and without a second login nothing shows. Settings › UI's account picker turns it off.
- The TODO panel's send menu says which account each agent runs on.
- In the Accounts sheet, the Escape after the one that closes the add form, a rename or a new profile closes the sheet. It used to do nothing until a click.

## 0.1.15

- **A machine's workspaces in your sidebar.** They sit under the project here that is a clone of the same repository, after your own, tagged with the machine, with their tabs and their agents' status, model and context. A project with no clone here gets a row at the end of the list. A project's count and its mark count them too, so an agent waiting on a machine marks the project here. When the machine is down its rows stay, dimmed, with the spinner still, and a tab with an agent says `waiting · seen 2 min ago`. Folding works on them; they can't be dragged and have no `+ Tab`, and a machine's tabs have no buttons.
- **Rename, close or remove a worktree there from its row.** Hovering a machine's workspace shows `✕` and `⋯`. Rename is the same field in the row. `✕` always asks, naming the machine, and for a worktree shows what that machine found: changes not committed, a lock, its teardown. The row says `removing…` until it is gone. With the machine down nothing is sent, and a toast says so. These go through your own `ssh` from this computer, so a window that is itself on another server shows the rows and says plainly that it can't act on them.
- **Its agents' notices reach you here**: the same toast, desktop notification and sound, `claude on vps needs you in shop › notes`, and **Go** picks that workspace.
- **A click picks a machine's workspace or tab.** For now the terminal's place shows a card with where it runs, what its agent is doing and its folder, and what you type there is not sent: drawing its tab here comes next. Clicking anything of yours goes back, and an agent of yours behind the card still tells you when it needs you.
- With projects and workspaces side by side, the projects' column takes its share of the width again; it had shrunk to its longest name.

## 0.1.14

- The window now says what only cornercase's own window can do for now, where you would look for it, and which cornercase issue it waits on: pairing a phone's browser or a Telegram or Discord chat (Settings › Remote), removing the worktrees of closed projects and deleting branches (the Worktrees sheet and the Remove questions), **Run setup** (a worktree's menu), importing a VS Code workspace (the `+` beside Projects) and a plugin's window processes (its card in Plugins).

## 0.1.13

- **Select lines and characters in the Files viewer and the Changes diff.** A click selects a line, a drag or ⇧-click a range of lines (a drag on the numbers keeps to whole lines), a drag on the text selects characters and a double click a word. Open, Ask agent and Copy float beside the selection: ask the workspace's agent about `path:12-30`, copy the text, or open it at that line. In Files, Copy keeps the file's own tabs and a long line's hidden end; in a diff, tabs may come as spaces until cornercase gives the window a line's own text. ⌘C (Ctrl+Shift+C on Linux and Windows) copies the selection too, and Esc clears it.
- **Find in the open file.** ⌘F (Ctrl+Shift+F on Linux and Windows) while the Files viewer has the focus, or its Find button, opens a field over the file: every match lights up, with a count such as `3 of 12`, and Enter and Shift+Enter move between them. A big file stays smooth. Elsewhere ⌘F still opens Search. Opening a result of a text search opens the field with your search in it, so you can go on through the file.
- After Ask agent the keys go to the agent's pane, so you can type your question right away.

## 0.1.12

- **Plugins reach the menus and the rail.** What a plugin offers for a project, a workspace, a tab or a pane shows at the bottom of that row's `⋯` and right-click menu, and of a pane's right-click menu, under the plugin's name. A plugin with a button gets a slot in the rail, after the docked panels: with one action a click runs it, with several it opens a menu of them. How it ended comes back as a toast and a popup opens over the terminal, as from the Plugins sheet. For now a button acts on what cornercase's own window shows and a popup needs that window open (usecornercase/cornercase-terminal#666); the slot's tooltip and the sheet say so.
- A plugin's action that fails now says how (`exit status: 3`) and points at its log, where it only said `cornercase plugin: failed`. Closing a plugin's popup with its `✕` no longer shows an error.

## 0.1.11

- **Changes filters by path.** A field over the file list keeps the files you name: a piece of a path (`order`), a pattern as in `.gitignore` (`*.test.js`, `src/api/**`), `!` to leave files out (`!*.lock`). The summary says how many are left (`3 of 31 files`); Enter gives your keys back to the pane, Escape clears it.
- **Open in…** on a project, a workspace or a pane takes its folder to your file manager, VS Code, Cursor, Zed or Sublime Text, whichever you have. A pane opens the folder its program is in.
- **A project's menu reaches more of the project.** Project settings… opens Settings on it, where a repository can now change the folders Free builds deletes, and Worktrees… lists that project's alone, with a button for every worktree.
- **Import only what you want.** Each section of a shared setup has a tick in the preview; what you untick stays as it is.
- **Processes closes a pane.** It asks first when a program runs there, and an agent's pane goes through Close agent.
- **Ports stops several at once.** Tick the ones to stop, or use Stop all for a workspace's; it asks once, naming each program.
- **A file of a run opens beside the Flow panel.** In the Flow panel a click shows the file in the Files panel, and ‹ Flow goes back, scrolled where you left it.
- **Help.** The rail's `?` now has the docs and the bug report beside the tours, and can reset the tours' progress.
- **The Discord forum's state in Settings › Remote**: ready, or the step it waits for. Choosing among several servers still takes cornercase's own window.

## 0.1.10

- **Usage of every machine.** Once you have machines, the Usage sheet has a row that picks this computer, one machine or all of them, for Limits, Stats and By agent alike.
- Under all, Stats adds the machines up and says that **most at once** is the largest peak of one machine, not a sum.
- Under all, Limits lists each machine's accounts under its name. A Claude Code account logged in on two of them shows once, with `on this computer, vps` under it, and its numbers are the latest reading, never added.
- Old numbers say so: a machine that is down shows the numbers it gave last with `seen 5 min ago`, one whose last answer failed says why and how old they are, and one that never answered says why instead of its rows.

## 0.1.9

- Once an agent has more than one login, the window says which account each agent runs on: after its model in the sidebar and the tab bar, and on a small button at the bottom of its pane. That button, or Switch account in a tab's or a pane's menu, moves the agent to another account in the same conversation, after its turn if it is busy, and tells you what happened. On a shell, the buttons say which account an agent typed there would start on. If you never added an account, nothing changes.

## 0.1.8

- **Search finds settings.** Type in ⌘F and the settings that match are listed after your projects, workspaces, agents and tabs, so those keep their places. Each shows where it lives and its value, such as `UI › sound  [x] on`. Click one or press Enter and Settings opens on that row, scrolled to it and marked for a moment, with nothing changed. A row that doesn't show yet is listed muted with what it needs. Results about accounts, machines, flows and plugins open their own sheets.
- Settings' own search now also finds a setting by the value it shows and by its page, such as `hidden` or `ui sound`.
- Typing while a sheet with no text field is open, such as Accounts, no longer types into the terminal behind it. Keys also keep working after a sheet opens from another one's text field: Escape used to do nothing until a click.

## 0.1.7

- Routines in the Queue: schedule an agent or a flow to start again and again, every so many minutes, hours, days or weeks, every day, every weekday or on a day of the week. Each run gets a fresh worktree from the up-to-date default branch and can remove its workspace when it finishes, if nothing would be lost. A routine shows its next time and its last runs, with why a run failed or kept its workspace, and you can pause it, resume it, start it now, edit it, or remove it with its runs and undo that. It only runs while cornercase's server runs, and only git repositories can have routines.

## 0.1.6

- **See what fills an agent's context.** Right-click a tab running an agent, or an agent's row in the sidebar, and pick **View context**. For Claude Code a dialog shows how full its window is and how that splits between the system prompt, the tools, MCP servers, memory files such as a long `AGENTS.md`, skills and the conversation, with each memory file and MCP server, the skill count and the tools that took the most. Nothing is typed into your agent and no tokens are spent, though its MCP servers start a second time while it reads; **Refresh** reads again. The other agents show their model and how full their context is.

## 0.1.5

- **Machines, a new sheet** (⇧⌘N; Ctrl+Alt+Shift+N on Linux and Windows): the other computers your agents can run on, which cornercase links to through your own `ssh`. It shows this computer and each machine with its link in words, live: `connecting…`, `linked · 0.13.1`, `unreachable · seen 2 min ago` with what `ssh` said under it, or `older` with **Update…**. **Add machine** opens a form that says at once what it would refuse and offers the hosts of your `~/.ssh/config`. Each machine can be edited, its link tried again, or removed, which leaves its server running there. To move the whole window to another server, ⇧⌘K still does that.
- Escape and the shortcuts keep working in a sheet after you answer a question over it; they used to stop until the next click.

## 0.1.4

- **See what would conflict before you merge.** Merge check, in a workspace's menu, says whether its work, committed or not, merges cleanly into its base branch and with the workspaces it shares files with, and which files would conflict and how. It works in a scratch copy, so nothing in your repository changes, and Ask agent hands the conflicts to the workspace's agent.
- **See when two workspaces change the same files.** Turn on Settings › Worktrees › shared files and both rows show `⇄` and how many files they share, and those files carry a `⇄` in the Changes panel. Rest the pointer on a mark to see which files and who else changes them; a click on a row's mark opens the merge check.

## 0.1.3

- Editing a flow in the Flows sheet: a prompt or the notes now take several lines, and a long one scrolls inside its field.
- Stages move up and down with ↑ and ↓, and moving or removing one keeps every loop pointing at the same stage. A loop that would no longer go back to an earlier stage is dropped, and a message says which.
- Removing a role also removes a stage it leaves empty.
- A role's and the orchestrator's arguments and variables can be edited in the form.
- The form ends with the plan of what you are editing, redrawn as you change it.
- A click past the end of a token typed in Settings, followed by a key, no longer closes the window.

## 0.1.2

- **Recap: an agent sums up what your agents did**, in every project, in a panel beside the terminal: the new icon on the rail, or ⇧⌘H (Ctrl+Alt+Shift+H on Linux and Windows). **Now** says where things stand and what waits on you first, **Yesterday** is for your daily (the last day you worked with agents, so on Monday it is Friday) and **7 days** goes through the week, project by project. Every conversation and pull request it names is a link: to the agent's pane, ready for you to answer, or to the pull request on the web. An agent writes it in the background, which can take a minute or more, so you can close the panel meanwhile; ↻ writes it again. Settings › Agents › Recap chooses the agent, its model and the language.
- When the window is too short for every icon on the rail, the panels' icons scroll, so Settings always shows.

## 0.1.1

- The window now needs cornercase 0.13.1 or newer on every platform, the release that brings machines and routines; run `cornercase update` if yours is older, and the window says so when it is.

## 0.1.0

- The window tells you when a new version of it is out and shows what changed; on Windows and Linux it installs it and opens again on the tab you were on.
- First release: a native window for cornercase, drawn on the GPU with GPUI. Downloads for macOS (universal, 12 or later), Windows (x64) and Linux (x86_64). The macOS one is signed and notarized by Apple, so macOS only asks once whether to open an app downloaded from the internet; the Windows and Linux ones are not signed yet. It needs cornercase 0.12.234 or newer, 0.12.287 or newer on Windows.
