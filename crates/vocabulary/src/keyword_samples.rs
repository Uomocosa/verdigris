use crate::logic;

#[macro_export]
macro_rules! for_each_keyword_sample {
    ($callback:ident) => {
        $callback! {
            evolve => $crate::keywords::evolve(),
            dethrone => $crate::keywords::dethrone(),
            outlast => $crate::keywords::outlast($crate::cost![1]),
            prowess => $crate::keywords::prowess(),
            extort => $crate::keywords::extort(),
            read_ahead => $crate::keywords::read_ahead(),
            haste => $crate::keywords::haste(),
            exploit => $crate::keywords::exploit(),
            menace => $crate::keywords::menace(),
            renown => $crate::keywords::renown(1),
            devoid => $crate::keywords::devoid(),
            ingest => $crate::keywords::ingest(),
            myriad => $crate::keywords::myriad(),
            enlist => $crate::keywords::enlist(),
            crew => $crate::keywords::crew(1),
            saddle => $crate::keywords::saddle(1),
            skulk => $crate::keywords::skulk(),
            hexproof => $crate::keywords::hexproof(),
            hexproof_from => $crate::keywords::hexproof_from($crate::card_text::black()),
            melee => $crate::keywords::melee(),
            fabricate => $crate::keywords::fabricate(1),
            indestructible => $crate::keywords::indestructible(),
            afflict => $crate::keywords::afflict(1),
            mentor => $crate::keywords::mentor(),
            afterlife => $crate::keywords::afterlife(1),
            riot => $crate::keywords::riot(),
            intimidate => $crate::keywords::intimidate(),
            boast => $crate::keywords::boast($crate::cost![1], $crate::card_text::draw(1)),
            decayed => $crate::keywords::decayed(),
            training => $crate::keywords::training(),
            landwalk => $crate::keywords::landwalk(
                $crate::card_text::land() & $crate::card_text::subtype($crate::SWAMP)
            ),
            lifelink => $crate::keywords::lifelink(),
            for_mirrodin => $crate::keywords::for_mirrodin(),
            toxic => $crate::keywords::toxic(1),
            protection => $crate::keywords::protection($crate::card_text::black()),
            exhaust => $crate::keywords::exhaust(
                $crate::cost![1],
                $crate::card_text::put_counters(3 * $crate::PLUS_ONE_PLUS_ONE).on($crate::THIS)
            ),
            reach => $crate::keywords::reach(),
            mobilize => $crate::keywords::mobilize(1),
            job_select => $crate::keywords::job_select(),
            shroud => $crate::keywords::shroud(),
            trample => $crate::keywords::trample(),
            vigilance => $crate::keywords::vigilance(),
            ward => $crate::keywords::ward($crate::cost![1]),
            banding => $crate::keywords::banding(),
            bands_with_other =>
                $crate::keywords::bands_with_other($crate::card_text::creature()),
            rampage => $crate::keywords::rampage(1),
            cumulative_upkeep => $crate::keywords::cumulative_upkeep($crate::cost![1]),
            flanking => $crate::keywords::flanking(),
            shadow => $crate::keywords::shadow(),
            cycling => $crate::keywords::cycling($crate::cost![1]),
            typecycling => $crate::keywords::typecycling(
                $crate::card_text::subtype($crate::MOUNTAIN),
                $crate::cost![1]
            ),
            transmute => $crate::keywords::transmute($crate::cost![1]),
            deathtouch => $crate::keywords::deathtouch(),
            echo => $crate::keywords::echo($crate::cost![1]),
            embalm => $crate::keywords::embalm($crate::cost![1]),
            epic => $crate::keywords::epic(),
            eternalize => $crate::keywords::eternalize($crate::cost![1]),
            encore => $crate::keywords::encore($crate::cost![1]),
            horsemanship => $crate::keywords::horsemanship(),
            fading => $crate::keywords::fading(1),
            flashback => $crate::keywords::flashback($crate::cost![2, U]),
            disturb => $crate::keywords::disturb($crate::cost![1, W]),
            craft => $crate::keywords::craft(
                $crate::terms::ExileMaterials::exactly(1, $crate::card_text::card_type($crate::terms::CardType::Artifact)),
                $crate::cost![1],
            ),
            prototype => $crate::keywords::prototype($crate::cost![3, G, G], $crate::pt!(3, 5)),
            fuse => $crate::keywords::fuse(),
            aftermath => $crate::keywords::aftermath(),
            jump_start => $crate::keywords::jump_start(),
            retrace => $crate::keywords::retrace(),
            spectacle => $crate::keywords::spectacle($crate::cost![R]),
            prowl => $crate::keywords::prowl($crate::cost![2, U]),
            freerunning => $crate::keywords::freerunning($crate::cost![3, B]),
            harmonize => $crate::keywords::harmonize($crate::cost![5, R, R]),
            mayhem => $crate::keywords::mayhem($crate::cost![1, R]),
            bargain => $crate::keywords::bargain(),
            emerge => $crate::keywords::emerge($crate::cost![5, U]),
            emerge_from => $crate::keywords::emerge_from($crate::card_text::artifact(), $crate::cost![2]),
            offering => $crate::keywords::offering($crate::card_text::subtype($crate::MOONFOLK)),
            splice => $crate::keywords::splice_onto($crate::card_text::subtype($crate::ARCANE), $crate::cost![1, R]),
            gift => $crate::keywords::gift($crate::keywords::a_tapped_fish()),
            entwine => $crate::keywords::entwine($crate::card_text::pay($crate::cost![2])),
            escalate => $crate::keywords::escalate($crate::card_text::pay($crate::cost![3])),
            spree => $crate::keywords::spree(),
            tiered => $crate::keywords::tiered(),
            station => $crate::keywords::station(),
            backup => $crate::keywords::backup(1),
            rebound => $crate::keywords::rebound(),
            warp => $crate::keywords::warp($crate::cost![3]),
            more_than_meets_the_eye =>
                $crate::keywords::more_than_meets_the_eye($crate::cost![1, W]),
            plot => $crate::keywords::plot($crate::cost![3, U]),
            foretell => $crate::keywords::foretell($crate::cost![1, U]),
            morph => $crate::keywords::morph($crate::cost![2]),
            megamorph => $crate::keywords::megamorph($crate::cost![1, G]),
            mutate => $crate::keywords::mutate($crate::cost![1, G, G]),
            disguise => $crate::keywords::disguise($crate::cost![4, B, B]),
            awaken => $crate::keywords::awaken(4, $crate::cost![5, U]),
            living_metal => $crate::keywords::living_metal(),
            evoke => $crate::keywords::evoke($crate::cost![2, U]),
            dash => $crate::keywords::dash($crate::cost![2, B]),
            overload => $crate::keywords::overload($crate::cost![6, U]),
            cleave => $crate::keywords::cleave($crate::cost![5, W]),
            bestow => $crate::keywords::bestow($crate::cost![4, G]),
            blitz => $crate::keywords::blitz($crate::cost![3, G]),
            surge => $crate::keywords::surge($crate::cost![1, R]),
            web_slinging => $crate::keywords::web_slinging($crate::cost![W]),
            escape => $crate::keywords::escape(
                $crate::card_text::pay($crate::cost![R, R])
                    & $crate::card_text::exile(
                        $crate::terms::Amount::Fixed(8)
                            * $crate::logic::Filter::from_in_zone($crate::GRAVEYARD.of($crate::YOU))
                    )
            ),
            fear => $crate::keywords::fear(),
            storm => $crate::keywords::storm(),
            gravestorm => $crate::keywords::gravestorm(),
            demonstrate => $crate::keywords::demonstrate(),
            defender => $crate::keywords::defender(),
            modular => $crate::keywords::modular(1),
            sunburst => $crate::keywords::sunburst(),
            ravenous => $crate::keywords::ravenous(),
            compleated => $crate::keywords::compleated(),
            bushido => $crate::keywords::bushido(1),
            soulshift => $crate::keywords::soulshift(1),
            double_strike => $crate::keywords::double_strike(),
            bloodthirst => $crate::keywords::bloodthirst(1),
            forecast => $crate::keywords::forecast(
                $crate::cost![W] & $crate::card_text::reveal($crate::THIS),
                $crate::card_text::target(1, $crate::card_text::creature())
                    .get($crate::pt!(+1, +1))
                    .until_end_of_turn()
            ),
            graft => $crate::keywords::graft(1),
            haunt => $crate::keywords::haunt(),
            cipher => $crate::keywords::cipher(),
            enchant => $crate::keywords::enchant($crate::card_text::creature()),
            vanishing => $crate::keywords::vanishing(1),
            suspend => $crate::keywords::suspend(1, $crate::cost![U]),
            impending => $crate::keywords::impending(1, $crate::cost![1]),
            absorb => $crate::keywords::absorb(1),
            fortify => $crate::keywords::fortify($crate::cost![1]),
            frenzy => $crate::keywords::frenzy(1),
            equip => $crate::keywords::equip($crate::cost![1]),
            poisonous => $crate::keywords::poisonous(1),
            transfigure => $crate::keywords::transfigure($crate::cost![1]),
            changeling => $crate::keywords::changeling(),
            champion => $crate::keywords::champion($crate::card_text::creature()),
            reinforce => $crate::keywords::reinforce(1, $crate::cost![1]),
            persist => $crate::keywords::persist(),
            first_strike => $crate::keywords::first_strike(),
            wither => $crate::keywords::wither(),
            exalted => $crate::keywords::exalted(),
            unearth => $crate::keywords::unearth($crate::cost![1]),
            annihilator => $crate::keywords::annihilator(1),
            level_up => $crate::keywords::level_up($crate::cost![1]),
            umbra_armor => $crate::keywords::umbra_armor(),
            flash => $crate::keywords::flash(),
            infect => $crate::keywords::infect(),
            battle_cry => $crate::keywords::battle_cry(),
            living_weapon => $crate::keywords::living_weapon(),
            undying => $crate::keywords::undying(),
            scavenge => $crate::keywords::scavenge($crate::cost![1]),
            unleash => $crate::keywords::unleash(),
            affinity => $crate::keywords::affinity_for($crate::card_text::card_type($crate::terms::CardType::Artifact)),
            flying => $crate::keywords::flying(),
            amplify => $crate::keywords::amplify(1),
            devour => $crate::keywords::devour(1),
            devour_quality => $crate::keywords::devour_quality(1, $crate::card_text::artifact()),
            tribute => $crate::keywords::tribute(1),
            buyback => $crate::keywords::buyback($crate::cost![3]),
            kicker => $crate::keywords::kicker($crate::cost![4]),
            multikicker => $crate::keywords::multikicker($crate::cost![W]),
            squad => $crate::keywords::squad($crate::cost![2]),
            replicate => $crate::keywords::replicate($crate::cost![1, U]),
            casualty => $crate::keywords::casualty(2),
            conspire => $crate::keywords::conspire(),
            reconfigure => $crate::keywords::reconfigure($crate::cost![R]),
            aura_swap => $crate::keywords::aura_swap($crate::cost![2, U]),
            offspring => $crate::keywords::offspring($crate::cost![2]),
            provoke => $crate::keywords::provoke(),
            split_second => $crate::keywords::split_second(),
            cascade => $crate::keywords::cascade(),
            hideaway => $crate::keywords::hideaway(4),
            ripple => $crate::keywords::ripple(4),
            recover => $crate::keywords::recover($crate::cost![R, R]),
            delve => $crate::keywords::delve(),
            convoke => $crate::keywords::convoke(),
            phasing => $crate::keywords::phasing(),
            dredge => $crate::keywords::dredge(5),
            madness => $crate::keywords::madness($crate::cost![R]),
            miracle => $crate::keywords::miracle($crate::cost![W]),
            improvise => $crate::keywords::improvise(),
            undaunted => $crate::keywords::undaunted(),
            ascend => $crate::keywords::ascend(),
            assist => $crate::keywords::assist(),
            max_speed => $crate::keywords::max_speed($crate::logic::Ability::from(
                $crate::keywords::flying(),
            )),
            start_your_engines => $crate::keywords::start_your_engines(),
            soulbond => $crate::keywords::soulbond(),
            daybound => $crate::keywords::daybound(),
            nightbound => $crate::keywords::nightbound(),
            ninjutsu => $crate::keywords::ninjutsu($crate::cost![1, U]),
            infinity => $crate::keywords::infinity($crate::logic::Ability::from(
                $crate::keywords::flying(),
            )),
            space_sculptor => $crate::keywords::space_sculptor(),
            visit => $crate::keywords::visit($crate::card_text::draw(1)),
            solved => $crate::keywords::solved($crate::logic::Ability::from(
            $crate::keywords::flying(),
            )),
            to_solve => $crate::keywords::to_solve($crate::logic::Condition::True),
            partner => $crate::keywords::partner(),
            partner_with => $crate::keywords::partner_with("Lore Weaver"),
            friends_forever => $crate::keywords::friends_forever(),
            choose_a_background => $crate::keywords::choose_a_background(),
            doctors_companion => $crate::keywords::doctors_companion(),
            hidden_agenda => $crate::keywords::hidden_agenda(),
            double_agenda => $crate::keywords::double_agenda(),
            companion => $crate::keywords::companion($crate::logic::Condition::True),
        }
    };
}

macro_rules! collect_samples {
    ($($name:ident => $constructor:expr),* $(,)?) => {
        vec![$((stringify!($name), $constructor)),*]
    };
}

#[must_use]
pub fn all_samples() -> Vec<(&'static str, logic::Keyword)> {
    for_each_keyword_sample!(collect_samples)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::terms;

    use super::all_samples;

    #[test]
    fn test_usage() {
        let samples = all_samples();
        let flying = samples.iter().find(|(name, _)| *name == "flying");
        assert!(
            matches!(flying, Some((_, keyword)) if keyword.id == terms::KeywordId("702.9/flying"))
        );
        for (_name, keyword) in &samples {
            let _ = keyword.abilities();
        }
    }

    #[test]
    fn every_keyword_module_has_a_sample() {
        let declared_modules = include_str!("keywords/mod.rs")
            .lines()
            .filter(|line| line.starts_with("pub mod r702_"))
            .count();
        let distinct_ids: HashSet<_> =
            all_samples().iter().map(|(_, keyword)| keyword.id).collect();
        assert!(
            distinct_ids.len() >= declared_modules,
            "{declared_modules} keyword modules but only {} distinct keyword ids: add a sample for the missing keyword",
            distinct_ids.len()
        );
    }

    #[test]
    fn every_sample_name_is_unique() {
        let samples = all_samples();
        let names: HashSet<_> = samples.iter().map(|(name, _)| *name).collect();
        assert_eq!(names.len(), samples.len());
    }
}
