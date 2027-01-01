use crate::ATTACK;
use crate::ATTACK_ALONE;
use crate::BECOME_BLOCKED;
use crate::BECOME_BLOCKED_BY;
use crate::BECOME_TARGET;
use crate::BLOCK;
use crate::BLOCK_A_CREATURE;
use crate::CAST;
use crate::CHAMPIONED;
use crate::COME_UNDER_CONTROL;
use crate::DEAL_COMBAT_DAMAGE;
use crate::DEAL_DAMAGE;
use crate::DESTROY;
use crate::DIE;
use crate::DISCARD;
use crate::DRAW;
use crate::DRAW_FROM_EMPTY_LIBRARY;
use crate::ENTER;
use crate::ENTER_WITH_LORE;
use crate::EXPLOITS_A_CREATURE;
use crate::FIRST_STRIKE_DAMAGE_STEP;
use crate::GAIN_LIFE;
use crate::ISNT_BLOCKED;
use crate::LEAVE_THE_BATTLEFIELD;
use crate::LETHAL_DAMAGE;
use crate::LORE_COUNTER_PUT;
use crate::LOSE_LIFE;
use crate::MOVE_TO_ZONE;
use crate::MUTATES;
use crate::OPEN_AN_ATTRACTION;
use crate::PUT_INTO_GRAVEYARD;
use crate::REGULAR_DAMAGE_STEP;
use crate::ROLL_TO_VISIT;
use crate::TURN_FACE_UP;
use crate::logic;
use crate::terms;

pub const YOU: logic::You = logic::You;
pub const ATTACKING: logic::AttackingCreature = logic::AttackingCreature;
pub const OPPONENT: logic::Players = logic::Players::Opponents;
pub const PLAYER: logic::Players = logic::Players::All;

/// The players a card names with "any" or "a" rather than one specific player.
///
/// 400.1: "Each player has their own library, hand, and graveyard. The other zones are shared by
/// all players." 400.3 sends an object that would go to any library, graveyard, or hand other than
/// its owner's to its owner's corresponding zone.
pub const ANY: logic::Players = logic::Players::All;

/// The controller of the groups a rule asks about (704.5j):
/// `CONTROLLER.choose(1, &copies)`. Which rule is asking rides on the game
/// the rule runs on, not on this word.
pub const CONTROLLER: logic::Chooser = logic::Chooser::Controller;

/// 701.26a: the tapped state, as a rule gives or takes it (`becomes(!TAPPED)`,
/// 701.26b). `tapped()` stays the filter word; a state is not a filter.
pub const TAPPED: logic::State = logic::State::of::<terms::Tapped>();

/// 508.5: the defending player state a rule gives (`becomes(DEFENDING_PLAYER_STATE)`,
/// 507.1). Named apart from `DEFENDING_PLAYER`, which is the role a card refers to.
pub const DEFENDING_PLAYER_STATE: logic::State = logic::State::of::<terms::DefendingPlayer>();

pub const HAND: terms::OwnedZoneName = terms::OwnedZoneName::new(terms::ZoneName::Hand);
pub const BATTLEFIELD: terms::BattlefieldName =
    terms::BattlefieldName::new(terms::ZoneName::Battlefield);
pub const GRAVEYARD: terms::OwnedZoneName = terms::OwnedZoneName::new(terms::ZoneName::Graveyard);
pub const LIBRARY: terms::LibraryName = terms::LibraryName::new(terms::ZoneName::Library);
pub const COMMAND_ZONE: terms::OwnedZoneName = terms::OwnedZoneName::new(terms::ZoneName::Command);
pub const EXILE: terms::Zone = terms::Zone::Exile;
pub const STACK: terms::Zone = terms::Zone::Stack;

pub const UNTAP: logic::Step = logic::Step::Untap;
pub const UPKEEP: logic::Step = logic::Step::Upkeep;
pub const DRAW_STEP: logic::Step = logic::Step::Draw;
pub const MAIN_1: logic::Step = logic::Step::PrecombatMain;
pub const BEGINNING_OF_COMBAT: logic::Step = logic::Step::BeginningOfCombat;
pub const DECLARE_ATTACKERS: logic::Step = logic::Step::DeclareAttackers;
pub const DECLARE_BLOCKERS: logic::Step = logic::Step::DeclareBlockers;
pub const COMBAT_DAMAGE: logic::Step = logic::Step::CombatDamage;
pub const END_OF_COMBAT: logic::Step = logic::Step::EndOfCombat;
pub const MAIN_2: logic::Step = logic::Step::PostcombatMain;
pub const END_STEP: logic::Step = logic::Step::End;
pub const CLEANUP: logic::Step = logic::Step::Cleanup;

/// The source of “it” in printed text such as “it gets +2/+0”: the ability's own source.
pub const THIS: terms::This = terms::This;

/// The word ‘target’ (702.96a), in `replace_all(TARGET).with(EACH)`.
pub const TARGET: terms::TargetWord = terms::TargetWord;

/// The word ‘each’ (702.96a), in `replace_all(TARGET).with(EACH)`.
pub const EACH: terms::EachWord = terms::EachWord;

/// Text found within square brackets (702.148a), in `remove_all(IN_SQUARE_BRACKETS)`.
pub const IN_SQUARE_BRACKETS: terms::InSquareBrackets = terms::InSquareBrackets;

/// 205.3m: the subtype category creatures and kindreds share ("every creature type", 702.73a).
pub const CREATURE_TYPE: terms::CreatureType = terms::CreatureType;

/// 105.1: the color, the quality `sharing_a(COLOR)` asks about.
pub const COLOR: terms::SharedQuality = terms::SharedQuality::Color;

pub const WHITE: terms::Color = terms::Color::White;
pub const BLUE: terms::Color = terms::Color::Blue;
pub const BLACK: terms::Color = terms::Color::Black;
pub const RED: terms::Color = terms::Color::Red;
pub const GREEN: terms::Color = terms::Color::Green;

pub const LOSES_LIFE: terms::ResultId = terms::ResultId("120.3a/loses-life");
pub const DAMAGE_MARKED: terms::ResultId = terms::ResultId("120.3e/damage-marked");

pub const PLUS_ONE_PLUS_ONE: terms::CounterId = terms::CounterId("122.1a/plus-one-plus-one");
pub const MINOTAUR: terms::SubtypeId = terms::SubtypeId("205.3m/minotaur");
pub const MITE: terms::SubtypeId = terms::SubtypeId("205.3m/mite");
pub const MINUS_ONE_MINUS_ONE: terms::CounterId = terms::CounterId("122.1a/minus-one-minus-one");
pub const POISON: terms::CounterId = terms::CounterId("122.1f/poison");
pub const LORE: terms::CounterId = terms::CounterId("122.1/lore");
pub const TIME: terms::CounterId = terms::CounterId("122.1/time");
pub const HATCHLING: terms::CounterId = terms::CounterId("122.1/hatchling");
pub const FADE: terms::CounterId = terms::CounterId("122.1/fade");
pub const AGE: terms::CounterId = terms::CounterId("122.1/age");
pub const LEVEL: terms::CounterId = terms::CounterId("122.1/level");
pub const CHARGE: terms::CounterId = terms::CounterId("122.1/charge");
/// 306.5b A planeswalker has the intrinsic ability “This permanent enters with a number of
/// loyalty counters on it equal to its printed loyalty number.”
///
/// 306.5c The loyalty of a planeswalker on the battlefield is equal to the number of loyalty
/// counters on it.
pub const LOYALTY: terms::CounterId = terms::CounterId("306.5b/loyalty");

/// 702.112b
///
/// Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
pub const RENOWNED: terms::Designation = terms::Designation("702.112/renowned");

/// 701.64b
///
/// Harnessed is a designation that has no rules meaning other than to act as a marker that other
/// spells and abilities can identify. Only permanents can be or become harnessed. Once a permanent
/// becomes harnessed, it stays harnessed until it leaves the battlefield. Harnessed is neither an
/// ability nor part of the permanent’s copiable values.
pub const HARNESSED: terms::Designation = terms::Designation("701.64/harnessed");

/// 701.37b
///
/// Monstrous is a designation that has no rules meaning other than to act as a marker that
/// the monstrosity action and other spells and abilities can identify. Only permanents can be or
/// become monstrous. Once a permanent becomes monstrous, it stays monstrous until it leaves the
/// battlefield. Monstrous is neither an ability nor part of the permanent’s copiable values.
pub const MONSTROUS: terms::Designation = terms::Designation("701.37/monstrous");

/// 719.3b
///
/// Solved is a designation a permanent can have. It has no rules meaning other than to act as a
/// marker that spells and abilities can identify. Once a permanent becomes solved, it stays
/// solved until it leaves the battlefield. The solved designation is neither an ability nor
/// part of the permanent’s copiable values.
pub const SOLVED: terms::Designation = terms::Designation("719.3/solved");

/// 702.171b
///
/// Saddled is a designation that has no rules meaning other than to act as a marker that
/// spells and abilities can identify. Only permanents can be or become saddled. Once a
/// permanent has become saddled, it stays saddled until the end of the turn or it leaves the
/// battlefield. Being saddled is not a part of the permanent’s copiable values.
pub const SADDLED: terms::Designation = terms::Designation("702.171/saddled");

/// 702.131c
///
/// The city’s blessing is a designation that has no rules meaning other than to act as a marker
/// that other rules and effects can identify. Any number of players may have the city’s blessing
/// at the same time.
pub const CITYS_BLESSING: terms::Designation = terms::Designation("702.131/citys-blessing");

/// 607.2a
///
/// If an object has an activated or triggered ability printed on it that instructs a player to
/// exile one or more cards and an ability printed on it that refers either to “the exiled cards” or
/// to cards “exiled with [this object],” these abilities are linked. The second ability refers only
/// to cards in the exile zone that were put there as a result of an instruction to exile them in
/// the first ability.
pub const EXILED: terms::Designation = terms::Designation("607.2a/exiled");

/// 103.2b
///
/// If any players wish to reveal a card with a companion ability that they own from outside
/// the game, they may do so. A player may reveal no more than one card this way, and they may do so
/// only if their deck fulfills the condition of that card’s companion ability. The revealed card
/// remains outside the game. (See rule 702.139, “Companion.”)
///
/// The designation marks that revealed card (702.139a) until the special action in 116.2g puts it
/// into its owner’s hand.
pub const REVEALED_COMPANION: terms::Designation = terms::Designation("103.2b/revealed-companion");

/// 702.106a
///
/// Hidden agenda is a static ability that functions as a conspiracy card with hidden
/// agenda is put into the command zone. “Hidden agenda” means “As you put this conspiracy card into
/// the command zone, turn it face down and secretly choose a card name.”
///
/// This designation marks that face-down conspiracy card until 702.106c turns it face up; it is not
/// the `FaceDown` status of a face-down spell or permanent (708).
pub const FACE_DOWN_CONSPIRACY: terms::Designation =
    terms::Designation("702.106a/face-down-conspiracy");

/// 406.3. Exiled cards are, by default, kept face up and may be examined by any player at any
/// time. Cards “exiled face down” can’t be examined by any player except when instructions allow
/// it.
///
/// 406.3a A card exiled face down has no characteristics, but the spell or ability that exiled it
/// may allow it to be played from exile.
///
/// This designation marks a card exiled face down (`exile(..).face_down()`, or a keyword that
/// exiles face down such as hideaway 702.75a and foretell 702.143a). It is not the `FaceDown`
/// status of a face-down spell or permanent (708). A zone change removes it (400.7).
pub const FACE_DOWN: terms::Designation = terms::Designation("406.3/face-down");

/// Bookkeeping only (for the 903.9a ask).
///
/// This commander object, now in a graveyard or exile, has already been asked whether its
/// owner puts it into the command zone since it entered that zone. The designation is dropped
/// by the next zone change (400.7), so a commander that leaves and returns is asked again.
pub const COMMANDER_RETURN_ASKED: terms::Designation =
    terms::Designation("903.9a/commander-return-asked");

/// 121.1/121.2: the first card a player has drawn this turn (702.94a “the first card you’ve
/// drawn this turn”). A marker the draw rule sets on that card as it is drawn.
pub const FIRST_CARD_DRAWN_THIS_TURN: terms::Designation =
    terms::Designation("121.1/first-card-drawn-this-turn");

pub const RESOLUTION_CAUSE: terms::EventId = terms::EventId("608.2/resolve");

pub const ARTIFACT: terms::CardType = terms::CardType::Artifact;
pub const CREATURE: terms::CardType = terms::CardType::Creature;
pub const ENCHANTMENT: terms::CardType = terms::CardType::Enchantment;
pub const INSTANT: terms::CardType = terms::CardType::Instant;
pub const LAND: terms::CardType = terms::CardType::Land;
pub const PLANESWALKER: terms::CardType = terms::CardType::Planeswalker;
pub const CONSPIRACY: terms::CardType = terms::CardType::Conspiracy;
pub const SORCERY: terms::CardType = terms::CardType::Sorcery;
pub const KINDRED: terms::CardType = terms::CardType::Kindred;

/// 205.4a: a legendary supertype.
pub const LEGENDARY: terms::Supertype = terms::Supertype::Legendary;

/// 205.4f: the world supertype (704.5k, the world rule).
pub const WORLD: terms::Supertype = terms::Supertype::World;

pub const ADVISOR: terms::SubtypeId = terms::SubtypeId("205.3m/advisor");
pub const ALLY: terms::SubtypeId = terms::SubtypeId("205.3m/ally");
pub const ANGEL: terms::SubtypeId = terms::SubtypeId("205.3m/angel");
pub const ARTIFICER: terms::SubtypeId = terms::SubtypeId("205.3m/artificer");
pub const ASSASSIN: terms::SubtypeId = terms::SubtypeId("205.3m/assassin");
pub const AVATAR: terms::SubtypeId = terms::SubtypeId("205.3m/avatar");
pub const BAT: terms::SubtypeId = terms::SubtypeId("205.3m/bat");
pub const BEAR: terms::SubtypeId = terms::SubtypeId("205.3m/bear");
pub const BEAST: terms::SubtypeId = terms::SubtypeId("205.3m/beast");
pub const AURA: terms::SubtypeId = terms::SubtypeId("205.3h/aura");
pub const BACKGROUND: terms::SubtypeId = terms::SubtypeId("205.3h/background");
pub const SAGA: terms::SubtypeId = terms::SubtypeId("205.3h/saga");
pub const ARCANE: terms::SubtypeId = terms::SubtypeId("205.3k/arcane");
pub const CASE: terms::SubtypeId = terms::SubtypeId("205.3h/case");
pub const BIRD: terms::SubtypeId = terms::SubtypeId("205.3m/bird");
pub const CAT: terms::SubtypeId = terms::SubtypeId("205.3m/cat");
pub const CENTAUR: terms::SubtypeId = terms::SubtypeId("205.3m/centaur");
pub const BERSERKER: terms::SubtypeId = terms::SubtypeId("205.3m/berserker");
pub const CLERIC: terms::SubtypeId = terms::SubtypeId("205.3m/cleric");
pub const CONSTRUCT: terms::SubtypeId = terms::SubtypeId("205.3m/construct");
pub const CYBERMAN: terms::SubtypeId = terms::SubtypeId("205.3m/cyberman");
pub const DJINN: terms::SubtypeId = terms::SubtypeId("205.3m/djinn");
pub const DINOSAUR: terms::SubtypeId = terms::SubtypeId("205.3m/dinosaur");
pub const DOCTOR: terms::SubtypeId = terms::SubtypeId("205.3m/doctor");
pub const DRONE: terms::SubtypeId = terms::SubtypeId("205.3m/drone");
pub const DRUID: terms::SubtypeId = terms::SubtypeId("205.3m/druid");
pub const DRYAD: terms::SubtypeId = terms::SubtypeId("205.3m/dryad");
pub const DWARF: terms::SubtypeId = terms::SubtypeId("205.3m/dwarf");
pub const ELDRAZI: terms::SubtypeId = terms::SubtypeId("205.3m/eldrazi");
pub const ELEMENTAL: terms::SubtypeId = terms::SubtypeId("205.3m/elemental");
pub const EQUIPMENT: terms::SubtypeId = terms::SubtypeId("205.3g/equipment");
pub const INFINITY: terms::SubtypeId = terms::SubtypeId("205.3g/infinity");
pub const FORTIFICATION: terms::SubtypeId = terms::SubtypeId("205.3g/fortification");
pub const ELF: terms::SubtypeId = terms::SubtypeId("205.3m/elf");
pub const FISH: terms::SubtypeId = terms::SubtypeId("205.3m/fish");
pub const FOOD: terms::SubtypeId = terms::SubtypeId("205.3g/food");
pub const FAERIE: terms::SubtypeId = terms::SubtypeId("205.3m/faerie");
pub const FOREST: terms::SubtypeId = terms::SubtypeId("205.3i/forest");
pub const GERM: terms::SubtypeId = terms::SubtypeId("205.3m/germ");
pub const GOAT: terms::SubtypeId = terms::SubtypeId("205.3m/goat");
pub const GOBLIN: terms::SubtypeId = terms::SubtypeId("205.3m/goblin");
pub const HALFLING: terms::SubtypeId = terms::SubtypeId("205.3m/halfling");
pub const HERO: terms::SubtypeId = terms::SubtypeId("205.3m/hero");
pub const HIPPOGRIFF: terms::SubtypeId = terms::SubtypeId("205.3m/hippogriff");
pub const HORROR: terms::SubtypeId = terms::SubtypeId("205.3m/horror");
pub const HUMAN: terms::SubtypeId = terms::SubtypeId("205.3m/human");
pub const IMP: terms::SubtypeId = terms::SubtypeId("205.3m/imp");
pub const OCTOPUS: terms::SubtypeId = terms::SubtypeId("205.3m/octopus");
pub const INSECT: terms::SubtypeId = terms::SubtypeId("205.3m/insect");
/// 205.3g: Attraction is an artifact type seen only on nontraditional Magic cards (717.1).
pub const ATTRACTION: terms::SubtypeId = terms::SubtypeId("205.3g/attraction");
pub const TIME_LORD: terms::SubtypeId = terms::SubtypeId("205.3m/time-lord");
pub const VAMPIRE: terms::SubtypeId = terms::SubtypeId("205.3m/vampire");
pub const WALL: terms::SubtypeId = terms::SubtypeId("205.3m/wall");
pub const ISLAND: terms::SubtypeId = terms::SubtypeId("205.3i/island");
pub const JACKAL: terms::SubtypeId = terms::SubtypeId("205.3m/jackal");
pub const ELEPHANT: terms::SubtypeId = terms::SubtypeId("205.3m/elephant");
pub const KAVU: terms::SubtypeId = terms::SubtypeId("205.3m/kavu");
pub const YETI: terms::SubtypeId = terms::SubtypeId("205.3m/yeti");
pub const KITHKIN: terms::SubtypeId = terms::SubtypeId("205.3m/kithkin");
pub const KOR: terms::SubtypeId = terms::SubtypeId("205.3m/kor");
pub const KRAKEN: terms::SubtypeId = terms::SubtypeId("205.3m/kraken");
pub const KNIGHT: terms::SubtypeId = terms::SubtypeId("205.3m/knight");
pub const KOBOLD: terms::SubtypeId = terms::SubtypeId("205.3m/kobold");
pub const MONK: terms::SubtypeId = terms::SubtypeId("205.3m/monk");
pub const MOONFOLK: terms::SubtypeId = terms::SubtypeId("205.3m/moonfolk");
pub const MOUNT: terms::SubtypeId = terms::SubtypeId("205.3m/mount");
pub const MOUNTAIN: terms::SubtypeId = terms::SubtypeId("205.3i/mountain");
pub const MUTANT: terms::SubtypeId = terms::SubtypeId("205.3m/mutant");
pub const MYR: terms::SubtypeId = terms::SubtypeId("205.3m/myr");
pub const NIGHTMARE: terms::SubtypeId = terms::SubtypeId("205.3m/nightmare");
pub const NINJA: terms::SubtypeId = terms::SubtypeId("205.3m/ninja");
pub const NISSA: terms::SubtypeId = terms::SubtypeId("205.3j/nissa");
pub const OGRE: terms::SubtypeId = terms::SubtypeId("205.3m/ogre");
/// 205.3m: Ooze is a creature type.
pub const OOZE: terms::SubtypeId = terms::SubtypeId("205.3m/ooze");
pub const OX: terms::SubtypeId = terms::SubtypeId("205.3m/ox");
pub const PEASANT: terms::SubtypeId = terms::SubtypeId("205.3m/peasant");
pub const PHYREXIAN: terms::SubtypeId = terms::SubtypeId("205.3m/phyrexian");
pub const PLAINS: terms::SubtypeId = terms::SubtypeId("205.3i/plains");
pub const PLANT: terms::SubtypeId = terms::SubtypeId("205.3m/plant");
pub const RABBIT: terms::SubtypeId = terms::SubtypeId("205.3m/rabbit");
pub const RANGER: terms::SubtypeId = terms::SubtypeId("205.3m/ranger");
pub const ROBOT: terms::SubtypeId = terms::SubtypeId("205.3m/robot");
pub const REBEL: terms::SubtypeId = terms::SubtypeId("205.3m/rebel");
pub const ROGUE: terms::SubtypeId = terms::SubtypeId("205.3m/rogue");
pub const SHAMAN: terms::SubtypeId = terms::SubtypeId("205.3m/shaman");
pub const SHAPESHIFTER: terms::SubtypeId = terms::SubtypeId("205.3m/shapeshifter");
pub const SLIVER: terms::SubtypeId = terms::SubtypeId("205.3m/sliver");
pub const SAMURAI: terms::SubtypeId = terms::SubtypeId("205.3m/samurai");
pub const SCOUT: terms::SubtypeId = terms::SubtypeId("205.3m/scout");
pub const SERVO: terms::SubtypeId = terms::SubtypeId("205.3m/servo");
pub const SNAKE: terms::SubtypeId = terms::SubtypeId("205.3m/snake");
pub const SOLDIER: terms::SubtypeId = terms::SubtypeId("205.3m/soldier");
pub const SPIRIT: terms::SubtypeId = terms::SubtypeId("205.3m/spirit");
pub const SWAMP: terms::SubtypeId = terms::SubtypeId("205.3i/swamp");
/// 205.3j Planeswalkers have their own unique set of subtypes; these subtypes are called
/// planeswalker types.
pub const TAMYIO: terms::SubtypeId = terms::SubtypeId("205.3j/tamiyo");
pub const JACE: terms::SubtypeId = terms::SubtypeId("205.3j/jace");
pub const WARRIOR: terms::SubtypeId = terms::SubtypeId("205.3m/warrior");
pub const VEHICLE: terms::SubtypeId = terms::SubtypeId("205.3g/vehicle");
pub const SPACECRAFT: terms::SubtypeId = terms::SubtypeId("205.3g/spacecraft");
pub const WIZARD: terms::SubtypeId = terms::SubtypeId("205.3m/wizard");
pub const WOLF: terms::SubtypeId = terms::SubtypeId("205.3m/wolf");
pub const WURM: terms::SubtypeId = terms::SubtypeId("205.3m/wurm");
pub const WEREWOLF: terms::SubtypeId = terms::SubtypeId("205.3m/werewolf");
pub const ZOMBIE: terms::SubtypeId = terms::SubtypeId("205.3m/zombie");

/// Every creature type named by a 205.3m subtype constant, for "is every creature type" facts.
pub const CREATURE_TYPES: &[terms::SubtypeId] = &[
    ADVISOR,
    ALLY,
    ANGEL,
    ARTIFICER,
    ASSASSIN,
    AVATAR,
    BAT,
    BEAR,
    BEAST,
    BERSERKER,
    BIRD,
    CAT,
    CENTAUR,
    CLERIC,
    CONSTRUCT,
    CYBERMAN,
    DJINN,
    DINOSAUR,
    DOCTOR,
    DRONE,
    DRUID,
    DRYAD,
    DWARF,
    ELDRAZI,
    ELEMENTAL,
    ELEPHANT,
    ELF,
    FAERIE,
    FISH,
    GERM,
    GOAT,
    GOBLIN,
    HALFLING,
    HERO,
    HIPPOGRIFF,
    HORROR,
    HUMAN,
    IMP,
    INSECT,
    JACKAL,
    KAVU,
    KITHKIN,
    KOR,
    KRAKEN,
    KNIGHT,
    KOBOLD,
    MINOTAUR,
    MITE,
    MONK,
    MOONFOLK,
    MOUNT,
    MUTANT,
    MYR,
    NIGHTMARE,
    NINJA,
    OCTOPUS,
    OGRE,
    OOZE,
    OX,
    PEASANT,
    PHYREXIAN,
    PLANT,
    RABBIT,
    RANGER,
    REBEL,
    ROBOT,
    ROGUE,
    SAMURAI,
    SCOUT,
    SERVO,
    SHAMAN,
    SHAPESHIFTER,
    SLIVER,
    SNAKE,
    SOLDIER,
    SPIRIT,
    TIME_LORD,
    VAMPIRE,
    WALL,
    WARRIOR,
    WIZARD,
    WOLF,
    WURM,
    WEREWOLF,
    YETI,
    ZOMBIE,
];

/// Every named definition (`src/definitions/`), for the rule registry.
pub static DEFINITIONS: std::sync::LazyLock<Vec<logic::Definition>> =
    std::sync::LazyLock::new(|| {
        vec![
            REGULAR_DAMAGE_STEP.into(),
            ATTACK.into(),
            ATTACK_ALONE.into(),
            ISNT_BLOCKED.into(),
            BECOME_BLOCKED.into(),
            BECOME_BLOCKED_BY.into(),
            BECOME_TARGET.into(),
            BLOCK.into(),
            BLOCK_A_CREATURE.into(),
            CAST.into(),
            CHAMPIONED.into(),
            COME_UNDER_CONTROL.erase(),
            DEAL_COMBAT_DAMAGE.into(),
            DEAL_DAMAGE.into(),
            DESTROY.into(),
            DIE.into(),
            DISCARD.into(),
            DRAW.into(),
            DRAW_FROM_EMPTY_LIBRARY.into(),
            ENTER.into(),
            ENTER_WITH_LORE.into(),
            EXPLOITS_A_CREATURE.into(),
            FIRST_STRIKE_DAMAGE_STEP.into(),
            GAIN_LIFE.into(),
            LEAVE_THE_BATTLEFIELD.into(),
            LETHAL_DAMAGE.into(),
            LORE_COUNTER_PUT.into(),
            LOSE_LIFE.into(),
            MUTATES.into(),
            PUT_INTO_GRAVEYARD.into(),
            MOVE_TO_ZONE.into(),
            OPEN_AN_ATTRACTION.into(),
            TURN_FACE_UP.into(),
            ROLL_TO_VISIT.into(),
        ]
    });

#[cfg(test)]
mod tests {
    use super::CREATURE_TYPES;

    #[test]
    fn creature_types_lists_every_subtype_constant() {
        let needle = ["205.3", "m/"].concat();
        assert_eq!(
            CREATURE_TYPES.len(),
            include_str!("constants.rs").matches(&needle).count()
        );
        let mut seen = std::collections::HashSet::new();
        assert!(CREATURE_TYPES.iter().all(|subtype| seen.insert(**subtype)));
    }
}
