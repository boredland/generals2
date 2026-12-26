use crate::defs::{DefId, ScienceId, UpgradeId};
use crate::entity::{EntityId, PlayerId};
use crate::fixed::{Angle, Vec2};

/// A player intent scheduled for a specific tick. Commands are the only input to the
/// simulation, so a replay is just the match setup plus this list.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Command {
    pub tick: u32,
    pub player: PlayerId,
    pub kind: CommandKind,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CommandKind {
    Move {
        units: Vec<EntityId>,
        target: Vec2,
    },
    Gather {
        units: Vec<EntityId>,
        pile: EntityId,
    },
    /// Place a foundation that faces `facing` and send `builder` to construct it. 0 is a building
    /// nobody turned, whose units come out on the side toward the map's centre (`World::exit_way`).
    Build {
        builder: EntityId,
        def: DefId,
        pos: Vec2,
        facing: Angle,
    },
    /// Send constructors to help finish an existing foundation.
    Construct {
        units: Vec<EntityId>,
        site: EntityId,
    },
    Train {
        producer: EntityId,
        def: DefId,
    },
    /// Cancels the last item in the producer's queue (unit or research) for a full refund.
    CancelTrain {
        producer: EntityId,
    },
    /// Cancels the last queued `item` of the producer's (a unit or research of that kind) for a
    /// full refund: a right click on its build-grid cell, as in Generals and OpenRA.
    CancelItem {
        producer: EntityId,
        item: crate::entity::Product,
    },
    /// Cancels the foundation `site` before it is finished: it is removed and its price paid
    /// back in full, and its constructors stop (Zero Hour's `onDozerCancelConstruct`).
    CancelConstruction {
        site: EntityId,
    },
    /// Sells the finished building `building` for `world::SELL_PERCENT` of its price: it goes
    /// at once, whatever it was making refunded in full and everyone inside stepping out.
    Sell {
        building: EntityId,
    },
    /// Sends `units` to repair at `target`, a finished building of the player's: constructors
    /// mend a damaged one, and any other damaged unit has itself mended there if it is a
    /// building that trains its kind.
    Repair {
        units: Vec<EntityId>,
        target: EntityId,
    },
    /// Queue the research of `upgrade` at a building that offers it.
    Research {
        producer: EntityId,
        upgrade: UpgradeId,
    },
    Stop {
        units: Vec<EntityId>,
    },
    /// Concede: the player is defeated and all their assets are removed.
    Surrender,
    /// Armed units chase and fire at one enemy entity.
    Attack {
        units: Vec<EntityId>,
        target: EntityId,
    },
    /// Armed units walk to `target`, fighting anything they meet on the way.
    AttackMove {
        units: Vec<EntityId>,
        target: Vec2,
    },
    /// Deployable units set up for their main gun (`deployed: true`) or pack up to move. Any
    /// order that moves a deployed unit packs it up first, so packing is rarely needed.
    Deploy {
        units: Vec<EntityId>,
        deployed: bool,
    },
    /// Use the player's power in `slot` at `at` (`World::powers_of`).
    Power {
        slot: u8,
        at: Vec2,
    },
    /// Spend a general's point on `science` (`Rules::sciences`).
    BuyScience {
        science: ScienceId,
    },
    /// Infantry walk to `container` (a building or vehicle of theirs, or an empty neutral one)
    /// and get in, as many as fit.
    Garrison {
        units: Vec<EntityId>,
        container: EntityId,
    },
    /// Everyone inside `container` gets out.
    Evacuate {
        container: EntityId,
    },
    /// From now on, units that `producer` (a building that trains units) finishes walk to
    /// `at` (OpenRA's `SetRallyPoint`); collectors from a supply center still go gathering.
    SetRally {
        producer: EntityId,
        at: Vec2,
    },
    /// Units whose ability `slot` (`Def::abilities`) is ready use it: one used where they stand at once, one aimed at an
    /// enemy (`aim`) once they have walked within its reach. An aim that doesn't fit the
    /// ability is refused.
    Ability {
        units: Vec<EntityId>,
        slot: u8,
        aim: Aim,
    },
    /// Armed units fire at bridge `bridge` (`MapDef::bridges` index) until it falls: Zero
    /// Hour's force-attack on a bridge, open to every player.
    AttackBridge {
        units: Vec<EntityId>,
        bridge: u16,
    },
    /// `units` stay where they stand and fire only at what comes within reach, until told
    /// otherwise. A plane, which can't, stops.
    Hold {
        units: Vec<EntityId>,
    },
    /// `units` guard `what`, a spot or a unit or building on their side (never `Aim::Here`):
    /// they fight whoever comes near it, don't chase far, and go back to it. Not for planes.
    Guard {
        units: Vec<EntityId>,
        what: Aim,
    },
    /// The order in the box (`CommandKind::queues`) once those given before it are done; right
    /// away for units with nothing to finish. A building is paid for and its foundation laid now.
    Queue(Box<CommandKind>),
    /// Constructors walk to an end of bridge `bridge` and repair it, as Zero Hour's dozers and
    /// workers repair a bridge at its towers.
    RepairBridge {
        units: Vec<EntityId>,
        bridge: u16,
    },
}

impl CommandKind {
    /// Whether it can wait for a unit's earlier orders (`Queue`): it tells units where to go
    /// or what to do there.
    pub fn queues(&self) -> bool {
        matches!(
            self,
            CommandKind::Move { .. }
                | CommandKind::Gather { .. }
                | CommandKind::Build { .. }
                | CommandKind::Construct { .. }
                | CommandKind::Repair { .. }
                | CommandKind::Attack { .. }
                | CommandKind::AttackMove { .. }
                | CommandKind::Garrison { .. }
                | CommandKind::AttackBridge { .. }
                | CommandKind::RepairBridge { .. }
                | CommandKind::Hold { .. }
                | CommandKind::Guard { .. }
        )
    }

    /// The units it orders about, for those that wait in line (`queues`).
    pub(crate) fn units_mut(&mut self) -> Option<&mut Vec<EntityId>> {
        match self {
            CommandKind::Move { units, .. }
            | CommandKind::Gather { units, .. }
            | CommandKind::Construct { units, .. }
            | CommandKind::Repair { units, .. }
            | CommandKind::Attack { units, .. }
            | CommandKind::AttackMove { units, .. }
            | CommandKind::Garrison { units, .. }
            | CommandKind::AttackBridge { units, .. }
            | CommandKind::RepairBridge { units, .. }
            | CommandKind::Hold { units }
            | CommandKind::Guard { units, .. } => Some(units),
            _ => None,
        }
    }
}

/// Why a command was ignored. Rejections are deterministic and do not change state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reject {
    NotOwner,
    NoSuchEntity,
    CannotBuild,
    CannotProduce,
    InsufficientFunds,
    InvalidPlacement,
    NotAConstructor,
    /// The units can't fire, or the target is not an enemy.
    CannotAttack,
    /// The collector has no supply center to bring anything to.
    NoDepot,
    QueueFull,
    /// None of the units can deploy.
    CannotDeploy,
    /// None of the units has an ability ready in that slot.
    AbilityNotReady,
    /// The player already has the one of it they may have (`Def::unique`), standing or in
    /// training.
    LimitReached,
    /// The player has no power in that slot, or it is still recharging.
    PowerNotReady,
    /// The point is unexplored (except for a recon), off the map, or (for an ambush) not open
    /// ground.
    InvalidTarget,
    /// The upgrade is already researched, or queued somewhere.
    AlreadyResearched,
    /// No unit can go in: none is infantry, the container is full, an enemy's, or holds none.
    CannotGarrison,
    /// Nothing to mend: the building is whole, or trains none of the damaged units.
    CannotRepair,
    /// The building can't be sold: unfinished, a civilian one, or a bunker.
    CannotSell,
    /// Every stand of the airfield has its plane, or one on order.
    NoStand,
    /// The player has none of the buildings it needs first (`Def::needs`).
    NeedsBuilding,
    /// It takes a science the player hasn't bought (`Def::science`), or one they can't buy yet:
    /// another side's, above their rank, or after one they lack.
    Locked,
    /// No general's point left to spend.
    NoPoint,
}

/// What a unit ability is aimed at (`AbilityKind::aim`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aim {
    /// Nothing: used where the unit stands.
    Here,
    Unit(EntityId),
    Point(Vec2),
}
