use gpui::SharedString;

use super::{KeyParts, SidebarKey};
use crate::model::bots::BotKey;
use crate::model::machines::LinkState;
use crate::model::{MachinePlace, MachineSeen, ThereWorkspace};
use crate::sidebar::arrange::Sizes;
use crate::sidebar::machine_rows::{FoldThere, ThereFolds};
use crate::sidebar::{Arrangement, Look, Renaming, Target};
use crate::test_util::{Change, each_change_moves};
use crate::ui::split::Split;

#[derive(Clone, Default)]
struct Inputs {
    session: u64,
    store: u64,
    hovered: Option<SharedString>,
    renaming: Option<Renaming>,
    there_folds: ThereFolds,
    agent_order: u64,
    personal: u64,
    flows: u64,
    look: Look,
    sizes: Sizes,
    widths: (f32, f32),
    place: Option<MachinePlace>,
    bots: u64,
    bot: Option<BotKey>,
    bots_page: bool,
}

impl Inputs {
    fn key(&self) -> SidebarKey {
        SidebarKey::of(&KeyParts {
            session: self.session,
            store: self.store,
            hovered: self.hovered.as_ref(),
            renaming: self.renaming.as_ref(),
            there_folds: &self.there_folds,
            agent_order: self.agent_order,
            personal: self.personal,
            flows: self.flows,
            look: &self.look,
            sizes: &self.sizes,
            widths: self.widths,
            place: self.place.as_ref(),
            bots: self.bots,
            bot: self.bot.as_ref(),
            bots_page: self.bots_page,
        })
    }
}

fn seen() -> MachineSeen {
    MachineSeen { name: "vps".into(), state: LinkState::Linked, ..MachineSeen::default() }
}

const CHANGES: &[Change<Inputs>] = &[
    ("the bots' revision", |i| i.bots += 1),
    ("the shown bot", |i| i.bot = Some(BotKey::here("prs"))),
    ("the shown bot's machine", |i| i.bot = Some(BotKey::on("vps", "prs"))),
    ("the bots page", |i| i.bots_page = true),
    ("the session", |i| i.session += 1),
    ("the store", |i| i.store += 1),
    ("the Agents section order", |i| i.agent_order += 1),
    ("an agent appearance", |i| i.personal += 1),
    ("a flow’s first frame", |i| i.flows += 1),
    ("the hovered row", |i| i.hovered = Some("row-3".into())),
    ("the row being renamed", |i| i.renaming = Some(Renaming::Here(Target::Tab(4)))),
    ("a fold on a machine", |i| {
        let (seen, ws) = (seen(), ThereWorkspace::default());
        i.there_folds.toggle(FoldThere::workspace(&seen, &ws));
    }),
    ("the arrangement", |i| i.look.arrangement = Arrangement::SideBySide),
    ("a stack's size", |i| i.sizes.stack = Split::new(240., 90., f32::INFINITY).restored(Some(300.), 900.)),
    ("the sidebar's width", |i| i.widths.0 += 10.),
    ("the pair's width", |i| i.widths.1 += 10.),
    ("the machine's place", |i| i.place = Some(MachinePlace::at(&seen(), &ThereWorkspace::default(), None))),
];

#[test]
fn each_input_of_the_sidebar_moves_its_key() {
    each_change_moves(CHANGES, Inputs::key);
}
