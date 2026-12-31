use std::path::Path;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use gpui::BoxShadow;
use mirrorworks::{Badge, CardFace, Credits, Frame, Pictures, Shape, TextLine};
use verdigris_rule_engine::cards::{self, ManaSymbol};
use verdigris_rule_engine::keywords::Keyword;

use crate::CardSnapshot;
use crate::cards::{CardImageCache, PrintedCard, TiltSource};

pub struct CardPicture {
    pub battlefield_face: CardFace,
    pub full_face: CardFace,
    pub pictures: Pictures,
}

#[atomic_delegates]
impl CardPicture {
    #[must_use]
    pub fn try_from_card(card: &CardSnapshot, cache: &CardImageCache) -> Option<Self> {}
}

#[atomic_delegates]
impl CardPicture {
    #[must_use]
    pub fn picture(&self, shape: Shape, width_px: u32) -> Option<TiltSource> {}

    #[must_use]
    pub fn actionable_shadows(card: &CardSnapshot, width: f32) -> Vec<BoxShadow> {}
}

impl CardPicture {
    #[must_use]
    pub fn face(&self, shape: Shape) -> CardFace {
        match shape {
            Shape::Battlefield => self.battlefield_face.clone(),
            Shape::Full => self.full_face.clone(),
        }
    }
}

#[rustfmt::skip]
impl CardPicture {
    #[must_use]
    pub fn picture_key(&self, shape: Shape, width_px: u32) -> u64 { self.face(shape).picture_key(shape, width_px, &self.pictures) }
}

#[atomic_delegates]
impl CardPicture {
    #[must_use]
    pub(crate) fn lost_all_abilities(card: &CardSnapshot) -> bool {}

    #[must_use]
    pub(crate) fn rules_text(card: &CardSnapshot) -> Vec<String> {}

    #[must_use]
    pub(crate) fn rules_lines(card: &CardSnapshot, printed_lines: &[String]) -> Vec<TextLine> {}

    #[must_use]
    pub(crate) fn art_jpeg(path: &Path) -> Option<Arc<Vec<u8>>> {}

    #[must_use]
    pub(crate) fn symbol_name(symbol: ManaSymbol) -> String {}

    #[must_use]
    pub(crate) fn face_for(
        card: &CardSnapshot,
        shape: Shape,
        printed: Option<&PrintedCard>,
        printed_lines: &[String],
    ) -> CardFace {
    }
}

impl CardPicture {
    #[must_use]
    pub(crate) fn frame_for(card: &CardSnapshot, shape: Shape) -> Frame {
        if shape == Shape::Battlefield && card.is_land() {
            let subtypes: Vec<cards::SubtypeId> =
                card.current_characteristics.as_ref().map_or_else(
                    || {
                        card.definition.as_ref().map_or_else(Vec::new, |definition| {
                            definition.type_line.subtypes.clone()
                        })
                    },
                    |current| current.subtypes.listed.clone(),
                );
            let basics: Vec<Frame> = subtypes
                .iter()
                .filter_map(|subtype| {
                    if *subtype == cards::PLAINS {
                        Some(Frame::White)
                    } else if *subtype == cards::ISLAND {
                        Some(Frame::Blue)
                    } else if *subtype == cards::SWAMP {
                        Some(Frame::Black)
                    } else if *subtype == cards::MOUNTAIN {
                        Some(Frame::Red)
                    } else if *subtype == cards::FOREST {
                        Some(Frame::Green)
                    } else {
                        None
                    }
                })
                .collect();
            if let [only] = basics.as_slice() {
                return *only;
            }
        }
        match card.colors().as_slice() {
            [] => {
                if card.is_land() {
                    Frame::Land
                } else {
                    Frame::Artifact
                }
            }
            [cards::Color::White] => Frame::White,
            [cards::Color::Blue] => Frame::Blue,
            [cards::Color::Black] => Frame::Black,
            [cards::Color::Red] => Frame::Red,
            [cards::Color::Green] => Frame::Green,
            _ => Frame::Gold,
        }
    }

    #[must_use]
    pub(crate) fn keyword_words(keyword: &Keyword) -> String {
        let id: &str = &keyword.id;
        id.rsplit('/').next().unwrap_or(id).replace('-', " ")
    }

    #[must_use]
    pub(crate) fn capitalised(words: &str) -> String {
        let mut chars = words.chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().collect::<String>() + chars.as_str()
        })
    }

    #[must_use]
    pub(crate) fn badge_for(keyword: &Keyword) -> Option<Badge> {
        match Self::keyword_words(keyword).as_str() {
            "flying" => Some(Badge::Flying),
            "first strike" => Some(Badge::FirstStrike),
            "double strike" => Some(Badge::DoubleStrike),
            "deathtouch" => Some(Badge::Deathtouch),
            "haste" => Some(Badge::Haste),
            "hexproof" => Some(Badge::Hexproof),
            "indestructible" => Some(Badge::Indestructible),
            "lifelink" => Some(Badge::Lifelink),
            "menace" => Some(Badge::Menace),
            "protection" => Some(Badge::Protection),
            "reach" => Some(Badge::Reach),
            "trample" => Some(Badge::Trample),
            "vigilance" => Some(Badge::Vigilance),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn split_reminder(segment: &str) -> (&str, &str) {
        let segment = segment.trim();
        match segment.find(" (") {
            Some(open) if segment.ends_with(')') => (
                segment.get(..open).unwrap_or(segment),
                segment.get(open..).unwrap_or(""),
            ),
            _ => (segment, ""),
        }
    }

    #[must_use]
    pub(crate) fn credits_for(printed: &PrintedCard) -> Option<Credits> {
        let artist = printed.artist.clone()?;
        Some(Credits {
            rarity: printed.rarity.chars().next().map(|letter| letter.to_ascii_uppercase()),
            collector_number: printed.collector_number.clone(),
            set_code: printed.set_code.clone(),
            artist,
            year: printed.year,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mirrorworks::{Badge, Change, Frame, Shape};
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, WIND_DRAKE};

    use crate::CardSnapshot;
    use crate::CardVisibility;
    use crate::cards::{CardImageCache, TiltSource, TiltedImage};
    use crate::layout;
    use crate::testing::PreviewCard;
    use crate::views;

    use super::CardPicture;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline())
            .expect("a front card gives a picture");
        let face = picture.face(Shape::Battlefield);
        assert_eq!(face.name, "Grizzly Bears");
        assert_ne!(picture.picture_key(Shape::Battlefield, 110), 0);
        let first = picture.picture(Shape::Battlefield, 110).expect("battlefield picture");
        let second = picture.picture(Shape::Battlefield, 110).expect("battlefield picture again");
        assert_eq!(first.key(), second.key());
        let TiltSource::Picture {
            image: first_image, ..
        } = first;
        let TiltSource::Picture {
            image: second_image,
            ..
        } = second;
        assert!(
            Arc::ptr_eq(&first_image, &second_image),
            "two calls at a resting size share one drawn picture"
        );
    }

    #[test]
    fn unchanged_grizzly_bears_face_is_all_printed() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("bears");
        let face = picture.face(Shape::Battlefield);
        assert_eq!(face.frame, Frame::Green);
        assert_eq!(face.mana_cost, vec!["1".to_owned(), "G".to_owned()]);
        assert_eq!(face.type_line.words, "Creature \u{2014} Bear");
        assert_eq!(face.type_line.change, Change::Printed);
        assert_eq!(
            face.power_toughness,
            Some(mirrorworks::TextLine {
                words: "2/2".to_owned(),
                change: Change::Printed,
            })
        );
        assert_eq!(face.rules_text, Vec::<mirrorworks::TextLine>::new());
        assert!(!face.is_tapped);
    }

    #[test]
    fn buffed_creature_face_raises_its_numbers_and_shows_counters() {
        use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;

        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .with_current_power_toughness(4, 4)
            .build();
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("bears");
        let face = picture.face(Shape::Battlefield);
        assert_eq!(face.power_toughness.as_ref().expect("pt").words, "4/4");
        assert_eq!(
            face.power_toughness.as_ref().expect("pt").change,
            Change::Raised
        );
        assert_eq!(face.counters.len(), 1);
        assert_eq!(face.counters[0].label, "+1/+1");
        assert_eq!(face.counters[0].amount, 2);
    }

    #[test]
    fn gained_keyword_is_its_own_gained_line_and_badge() {
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{GIANT_GROWTH, JUMP, MockGame, P1, P2};

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([GIANT_GROWTH, JUMP]).mana_pool(mana![G, U]),
            P2,
        ]);
        let [bears] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).expect("bears");
        let [growth] = game
            .player(p1)
            .cards_in(verdigris_rule_engine::HAND)
            .exactly::<1>(GIANT_GROWTH)
            .expect("growth");
        let [jump] =
            game.player(p1).cards_in(verdigris_rule_engine::HAND).exactly::<1>(JUMP).expect("jump");
        game.play([
            p1.cast(growth).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
            p1.cast(jump).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])
        .expect("both spells resolve");
        let card = CardSnapshot::from_zone(&mut game, p1, verdigris_rule_engine::BATTLEFIELD, p1)
            .into_iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("snapshot on the battlefield");
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("bears");
        let face = picture.face(Shape::Full);
        assert!(
            face.rules_text
                .iter()
                .any(|line| line.words == "Flying" && line.change == Change::Gained),
            "gained flying line: {:?}",
            face.rules_text
        );
        assert!(picture.face(Shape::Battlefield).badges.contains(&Badge::Flying));
        assert!(
            !face.badges.contains(&Badge::Flying),
            "badges are battlefield only"
        );
    }

    #[test]
    fn lost_all_abilities_marks_every_line_lost() {
        use verdigris_rule_engine::testing::{GRAVITY_SPHERE, MockGame, P1, P2};

        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([WIND_DRAKE, GRAVITY_SPHERE]), P2]);
        let [_drake] = game
            .player(p1)
            .cards_in(verdigris_rule_engine::BATTLEFIELD)
            .exactly::<1>(WIND_DRAKE)
            .expect("drake");
        game.play([p1.pass_priority()]).expect("static applies");
        let card = CardSnapshot::from_zone(&mut game, p1, verdigris_rule_engine::BATTLEFIELD, p1)
            .into_iter()
            .find(|card| card.name() == "Wind Drake")
            .expect("snapshot on the battlefield");
        assert!(
            CardPicture::lost_all_abilities(&card),
            "flying was its only ability"
        );
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("drake");
        let lines = picture.face(Shape::Full).rules_text;
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].words, "Flying");
        assert_eq!(lines[0].change, Change::Lost);
        let mut only_flying_lost = verdigris_rule_engine::cards::Characteristics::from_printed(
            card.definition.as_ref().expect("a face-up battlefield card"),
            true,
        );
        only_flying_lost.keywords = vec![verdigris_rule_engine::keywords::vigilance()];
        let partial = CardSnapshot::from_engine(
            card.entity,
            card.definition.clone(),
            card.current_power_toughness,
            Some(Box::new(only_flying_lost)),
            None,
            Some(&card.counters),
            CardVisibility::Front,
            false,
            false,
        );
        let split = CardPicture::rules_lines(&partial, &["Flying, vigilance".to_owned()]);
        assert_eq!(split[0].change, Change::Lost);
        assert_eq!(split[1].words, "vigilance");
        assert_eq!(split[1].change, Change::Printed);
    }

    #[test]
    fn gained_and_lost_keywords_both_show_on_the_face() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{ACT_OF_TREASON, GRAVITY_SPHERE, MockGame, P1, P2};

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE, GRAVITY_SPHERE])
                .hand([ACT_OF_TREASON])
                .mana_pool(mana![R, R, R]),
            P2,
        ]);
        let [drake] = game
            .player(p1)
            .cards_in(verdigris_rule_engine::BATTLEFIELD)
            .exactly::<1>(WIND_DRAKE)
            .expect("drake");
        let [treason] = game
            .player(p1)
            .cards_in(verdigris_rule_engine::HAND)
            .exactly::<1>(ACT_OF_TREASON)
            .expect("act of treason");
        game.play([
            p1.cast(treason).targeting(drake),
            p1.pass_priority(),
            p2.pass_priority(),
        ])
        .expect("treason resolves, gravity sphere applies");
        let card = CardSnapshot::from_zone(&mut game, p1, verdigris_rule_engine::BATTLEFIELD, p1)
            .into_iter()
            .find(|card| card.name() == "Wind Drake")
            .expect("snapshot on the battlefield");
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("drake");
        let lines = picture.face(Shape::Full).rules_text;
        assert!(
            lines.iter().any(|line| line.words == "Flying" && line.change == Change::Lost),
            "lost flying line: {lines:?}"
        );
        assert!(
            lines.iter().any(|line| line.words == "Haste" && line.change == Change::Gained),
            "gained haste line: {lines:?}"
        );
    }

    #[test]
    fn lowered_cost_stays_printed_on_the_face_and_lowers_now() {
        use verdigris_rule_engine::HAND;
        use verdigris_rule_engine::cards;
        use verdigris_rule_engine::testing::{
            LIGHTNING_BOLT, MockGame, P1, P2, THALIA_GUARDIAN_OF_THRABEN,
        };

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT]),
            P2,
        ]);
        let [_thalia] = game
            .player(p1)
            .cards_in(verdigris_rule_engine::BATTLEFIELD)
            .exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)
            .expect("thalia");
        let [_bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).expect("bolt");
        game.play([p1.pass_priority()]).expect("static applies");
        let card = CardSnapshot::from_zone(&mut game, p1, HAND, p1)
            .into_iter()
            .find(|card| card.name() == "Lightning Bolt")
            .expect("bolt snapshot");
        let picture = CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("bolt");
        assert_eq!(picture.face(Shape::Full).mana_cost, vec!["R".to_owned()]);
        assert_eq!(
            card.cost_now,
            Some(vec![cards::ManaSymbol::Generic(1), cards::ManaSymbol::Red])
        );
    }

    #[test]
    fn forest_frame_differs_by_shape_and_two_colours_are_gold() {
        use verdigris_rule_engine::testing::{BLIND_HUNTER, FOREST};

        let forest = PreviewCard::new((FOREST.definition)()).build();
        let picture =
            CardPicture::try_from_card(&forest, &CardImageCache::offline()).expect("forest");
        assert_eq!(picture.face(Shape::Battlefield).frame, Frame::Green);
        assert_eq!(picture.face(Shape::Full).frame, Frame::Land);
        let hunter = PreviewCard::new((BLIND_HUNTER.definition)()).build();
        let picture =
            CardPicture::try_from_card(&hunter, &CardImageCache::offline()).expect("hunter");
        assert_eq!(picture.face(Shape::Full).frame, Frame::Gold);
        assert_eq!(picture.face(Shape::Battlefield).frame, Frame::Gold);
    }

    #[test]
    fn face_down_card_gives_no_face() {
        use bevy::prelude::Entity;

        use crate::CardSnapshot;

        let card = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GRIZZLY_BEARS.definition)()),
            None,
            None,
            None,
            None,
            CardVisibility::Back,
            false,
            false,
        );
        assert!(CardPicture::try_from_card(&card, &CardImageCache::offline()).is_none());
        let hidden = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GRIZZLY_BEARS.definition)()),
            None,
            None,
            None,
            None,
            CardVisibility::Hidden,
            false,
            false,
        );
        assert!(CardPicture::try_from_card(&hidden, &CardImageCache::offline()).is_none());
    }

    #[test]
    fn land_that_became_a_creature_shows_new_type_line_and_pt() {
        use verdigris_rule_engine::HAND;
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{AWAKENING_OF_VITU_GHAZI, FOREST, MockGame, P1, P2};

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST])
                .hand([AWAKENING_OF_VITU_GHAZI])
                .mana_pool(mana![G, G, G, G, G]),
            P2,
        ]);
        let [forest] = game
            .player(p1)
            .cards_in(verdigris_rule_engine::BATTLEFIELD)
            .exactly::<1>(FOREST)
            .expect("forest");
        let [awakening] = game
            .player(p1)
            .cards_in(HAND)
            .exactly::<1>(AWAKENING_OF_VITU_GHAZI)
            .expect("awakening");
        game.play([
            p1.cast(awakening).targeting(forest),
            p1.pass_priority(),
            p2.pass_priority(),
        ])
        .expect("awakening resolves");
        let card = CardSnapshot::from_zone(&mut game, p1, verdigris_rule_engine::BATTLEFIELD, p1)
            .into_iter()
            .find(|card| card.name() == "Forest")
            .expect("snapshot on the battlefield");
        assert!(card.is_creature());
        let picture =
            CardPicture::try_from_card(&card, &CardImageCache::offline()).expect("forest");
        let face = picture.face(Shape::Battlefield);
        assert_eq!(face.power_toughness.as_ref().expect("pt").words, "9/9");
        assert_eq!(face.type_line.change, Change::Gained);
        assert_ne!(face.type_line.words, "Land \u{2014} Forest");
    }

    #[test]
    fn missing_art_draws_without_art_and_arriving_art_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let mut cache = CardImageCache::offline();
        cache.committed_dir = dir.path().to_path_buf();
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let before = CardPicture::try_from_card(&card, &cache).expect("card without art");
        assert!(before.pictures.art_jpeg.is_none());
        assert!(
            before.picture(Shape::Full, 300).is_some(),
            "draws without art"
        );
        let art = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/cards/grizzly_bears__art_crop.jpg"
        ))
        .expect("committed art");
        std::fs::write(dir.path().join("grizzly_bears__art_crop.jpg"), &art).expect("write art");
        let after = CardPicture::try_from_card(&card, &cache).expect("card with art");
        assert!(
            after.pictures.art_jpeg.is_some(),
            "art is read when it arrives"
        );
        assert_ne!(
            before.picture_key(Shape::Full, 300),
            after.picture_key(Shape::Full, 300)
        );
        let again = CardPicture::try_from_card(&card, &cache).expect("card again");
        assert!(
            Arc::ptr_eq(
                after.pictures.art_jpeg.as_ref().expect("art"),
                again.pictures.art_jpeg.as_ref().expect("art again")
            ),
            "the art file is read from disk once"
        );
    }

    #[test]
    fn picture_draw_timing() {
        use std::time::Instant;

        use crate::testing::{PreviewBoardState, engine_for_preview};

        let hand_layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let hand_width_px = TiltedImage::whole_number(
            layout::HAND_CARD_HEIGHT_DESIGN.mul_add(views::CARD_ASPECT * hand_layout.scale, 0.0),
        );
        let cache = CardImageCache::offline();
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = host.snapshot(0);
        let mut keys = std::collections::HashSet::new();
        let draw_board = |keys: &mut std::collections::HashSet<u64>| {
            for player in &board.players {
                for card in &player.battlefield {
                    if let Some(picture) = CardPicture::try_from_card(card, &cache) {
                        keys.insert(picture.picture_key(Shape::Battlefield, 220));
                        let _ = picture.picture(Shape::Battlefield, 220);
                    }
                }
            }
            for card in &board.players[0].hand {
                if let Some(picture) = CardPicture::try_from_card(card, &cache) {
                    keys.insert(picture.picture_key(Shape::Full, hand_width_px));
                    let _ = picture.picture(Shape::Full, hand_width_px);
                }
            }
        };
        let started = Instant::now();
        draw_board(&mut keys);
        let first = started.elapsed();
        let started = Instant::now();
        draw_board(&mut keys);
        let later = started.elapsed();
        eprintln!(
            "card_picture timing (busy board, empty cache): first frame {first:?}, later frame {later:?}, distinct picture keys {} of {} battlefield+hand cards",
            keys.len(),
            board.players.iter().map(|p| p.battlefield.len()).sum::<usize>()
                + board.players[0].hand.len()
        );
    }
}
