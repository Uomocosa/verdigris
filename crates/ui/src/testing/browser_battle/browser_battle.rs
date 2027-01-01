use atomic_delegate_macros::atomic_delegates;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;

use bevy::prelude::Entity;
use chromiumoxide::Browser;
use chromiumoxide::BrowserConfig;
use chromiumoxide::page::Page;
use futures::StreamExt;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::turns;
use verdigris_server::Server;

use crate::testing;

type BrowserResult<T> = Result<T, verdigris_rule_engine::testing::PlayError>;

const LOCAL_SECRET: &str = "browser-battles-secret";

pub struct BrowserBattle {
    pub(crate) game: verdigris_rule_engine::testing::MockGame,
    pub(crate) players: [verdigris_rule_engine::testing::TestPlayer; 2],
    pub(crate) runtime: tokio::runtime::Runtime,
    pub(crate) pages: [Page; 2],
    pub(crate) browsers: [Option<Browser>; 2],
    pub(crate) server: Server,
    pub(crate) server_handle: Option<tokio::task::JoinHandle<std::process::ExitCode>>,
    pub(crate) video: Option<testing::browser_battle::VideoRecorder>,
    pub(crate) revisions: [u64; 2],
    pub(crate) tried: HashSet<String>,
    pub(crate) expected_revision: u64,
    pub(crate) card_names: std::collections::HashMap<Entity, String>,
    pub(crate) name: String,
    pub(crate) last_click: std::sync::Mutex<(usize, f64, f64)>,
}

impl BrowserBattle {
    pub fn new_commander() -> Self {
        let (game, players) = verdigris_rule_engine::testing::MockGame::new([
            verdigris_rule_engine::testing::P1,
            verdigris_rule_engine::testing::P2,
        ]);
        Self::from_battle_setup(1, turns::Step::PrecombatMain, None, game, players)
    }

    pub(crate) fn from_battle_setup(
        turn_number: u32,
        step: turns::Step,
        prepared: Option<[verdigris_rule_engine::testing::PlayerSetup; 2]>,
        inner: verdigris_rule_engine::testing::MockGame,
        players: [verdigris_rule_engine::testing::TestPlayer; 2],
    ) -> Self {
        static NEXT_NAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = Self::page_dir().unwrap_or_else(|| panic!("{}", Self::missing_page_message()));
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("a tokio runtime");
        let secret = LOCAL_SECRET.to_owned();
        let server = Server::from_parts(
            secret.clone(),
            dir,
            dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("verdigris/browser-battles"),
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("a local address").port();
        let serving = server.clone();
        let server_handle = runtime.spawn(async move { serving.serve_on(listener).await });
        let number = NEXT_NAME.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let (has_prepared, name) = (prepared.is_some(), Self::battle_words(number));
        let (browsers, pages) = runtime.block_on(async {
            let want_prepared = prepared.is_some();
            let code = match prepared {
                Some(setups) => Self::prepared_code(&server, turn_number, step, setups).await,
                None => String::new(),
            };
            assert!(
                !code.is_empty() || !want_prepared,
                "the server never became ready for a prepared game"
            );
            let home = format!("http://127.0.0.1:{port}/{secret}/");
            let game_url = if code.is_empty() {
                home.clone()
            } else {
                format!("http://127.0.0.1:{port}/{secret}/game/{code}")
            };
            let mut browsers: [Option<Browser>; 2] = [None, None];
            let mut pages: [Option<Page>; 2] = [None, None];
            for seat in 0..2 {
                let config = Self::chrome_config(seat, number);
                let (browser, mut handler) = Browser::launch(config).await.expect("launch Chrome");
                tokio::spawn(async move {
                    while let Some(event) = handler.next().await {
                        if let Err(error) = event {
                            eprintln!("browser-battle handler: {error}");
                        }
                    }
                });
                pages[seat] = Some(browser.new_page(game_url.as_str()).await.expect("open page"));
                browsers[seat] = Some(browser);
                if seat == 0 && want_prepared {
                    let first = &pages[0];
                    let deadline = Instant::now()
                        .checked_add(Duration::from_secs(60))
                        .unwrap_or_else(Instant::now);
                    loop {
                        let joined = match first {
                            Some(page) => page
                                .evaluate(
                                    "document.querySelector('#screen-waiting')?.classList.contains('show') || document.querySelector('#game-state')?.dataset.screen === 'board'",
                                )
                                .await
                                .ok()
                                .and_then(|result| result.into_value::<bool>().ok())
                                .unwrap_or(false),
                            None => false,
                        };
                        if joined || Instant::now() >= deadline {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(250)).await;
                    }
                }
            }
            let pages = [pages[0].take().expect("Alice page"), pages[1].take().expect("Bob page")];
            (browsers, pages)
        });
        let mut battle = Self {
            game: inner,
            players,
            runtime,
            pages,
            browsers,
            server,
            server_handle: Some(server_handle),
            video: None,
            revisions: [0, 0],
            tried: HashSet::new(),
            expected_revision: 0,

            card_names: std::collections::HashMap::new(),
            name,
            last_click: std::sync::Mutex::new((0, 0.0, 0.0)),
        };
        if has_prepared {
            battle.wait_board_ready().expect("the pages never reached the board");
            battle.wait_card_pictures().expect("the card pictures never loaded");
        }
        battle.expected_revision = battle.revision(0);
        battle
    }
}

#[rustfmt::skip]
impl verdigris_rule_engine::testing::traits::battle::Battle for BrowserBattle {
    fn new(players: [verdigris_rule_engine::testing::PlayerSetup; 2]) -> (Self, [verdigris_rule_engine::testing::TestPlayer; 2]) {
        Self::new_on_turn(1, turns::Step::PrecombatMain, players)
    }

    fn new_on_turn(
        turn_number: u32,
        step: turns::Step,
        players: [verdigris_rule_engine::testing::PlayerSetup; 2],
    ) -> (Self, [verdigris_rule_engine::testing::TestPlayer; 2]) {
        Self::new_on_turn_inner(turn_number, step, players)
    }

    fn play(
        &mut self,
        steps: impl IntoIterator<Item = verdigris_rule_engine::testing::TestPlayerActions>,
    ) -> BrowserResult<()> {
        Self::play_battle(self, steps)
    }

    fn as_mock_game(&self) -> &verdigris_rule_engine::testing::MockGame {
        &self.game
    }

    fn as_mock_game_mut(&mut self) -> &mut verdigris_rule_engine::testing::MockGame {
        &mut self.game
    }
}

#[rustfmt::skip]
impl Drop for BrowserBattle {
    fn drop(&mut self) {
        Self::drop_battle(self);
    }
}
#[atomic_delegates]
impl BrowserBattle {
    pub(crate) fn chrome_config(seat: usize, boot_number: u64) -> BrowserConfig {}

    pub(crate) fn wait_revision(&mut self, seat: usize, at_least: u64) -> BrowserResult<()> {}
    pub(crate) fn click_at(
        &self,
        seat: usize,
        x: f64,
        y: f64,
        label: &str,
        with_ring: bool,
    ) -> BrowserResult<()> {
    }
    pub(crate) fn find(
        &self,
        query: &testing::browser_battle::ElementQuery,
        timeout_secs: u64,
    ) -> BrowserResult<testing::browser_battle::FoundElement> {
    }
    pub(crate) fn play_battle(
        browser_battle: &mut Self,
        steps: impl IntoIterator<Item = verdigris_rule_engine::testing::TestPlayerActions>,
    ) -> BrowserResult<()> {
    }
    pub(crate) fn drop_battle(browser_battle: &mut Self) {}
    pub(crate) fn new_on_turn_inner(
        turn_number: u32,
        step: turns::Step,
        players: [verdigris_rule_engine::testing::PlayerSetup; 2],
    ) -> (Self, [verdigris_rule_engine::testing::TestPlayer; 2]) {
    }

    pub(crate) fn click_named_button(&self, seat: usize, label: &str) -> BrowserResult<()> {}

    pub(crate) fn elements_summary(&self, seat: usize) -> String {}
    pub(crate) fn revision(&self, seat: usize) -> u64 {}
    pub(crate) fn card_name(&self, entity: Entity) -> String {}
    pub(crate) fn perform(
        &mut self,
        seat: usize,
        step: &verdigris_rule_engine::testing::RecordedAction,
    ) -> BrowserResult<bool> {
    }
    pub(crate) fn perform_combat(
        &mut self,
        seat: usize,
        step: &verdigris_rule_engine::testing::RecordedAction,
    ) -> Result<bool, verdigris_rule_engine::testing::PlayError> {
    }

    pub(crate) fn finish_video(&mut self) {}
    pub(crate) fn missing_page_message() -> String {}
    pub(crate) fn battle_words(boot_number: u64) -> String {}
    pub(crate) fn wait_card_pictures(&mut self) -> BrowserResult<()> {}

    pub(crate) fn page_dir() -> Option<PathBuf> {}
    pub(crate) fn eval(&self, seat: usize, expression: &str) -> Result<String, String> {}
    pub(crate) fn same_name_occurrence(&mut self, entity: Entity) -> usize {}
    pub(crate) fn click_card(
        &mut self,
        seat: usize,
        entity: Entity,
        places: &[&str],
    ) -> BrowserResult<()> {
    }
    pub(crate) fn compare(&mut self) -> BrowserResult<()> {}
    pub(crate) fn expected_zones(&mut self, viewer: usize) -> Vec<String> {}
    pub(crate) fn page_zones(&self, viewer: usize) -> Vec<String> {}
    pub(crate) fn dom_click(&self, seat: usize, selector: &str) -> BrowserResult<()> {}
    pub(crate) fn commander_setup(&mut self) -> BrowserResult<()> {}
    pub(crate) fn play_commander(&mut self) -> BrowserResult<()> {}
    pub(crate) fn commander_act(&mut self, seat: usize) -> BrowserResult<bool> {}
    pub(crate) fn commander_choices(
        seat: usize,
        state: &serde_json::Value,
        elements: &[testing::browser_battle::PageElement],
    ) -> Vec<(testing::browser_battle::PageElement, String)> {
    }
    pub(crate) fn declare_nothing(&mut self, seat: usize) -> BrowserResult<bool> {}
    pub(crate) fn wait_change(
        &self,
        seat: usize,
        state: &serde_json::Value,
        elements: &[testing::browser_battle::PageElement],
        timeout_secs: u64,
    ) -> bool {
    }
}

impl BrowserBattle {
    pub(crate) fn wait_board_ready(&self) -> BrowserResult<()> {
        for seat in 0..2 {
            self.wait_for_script(
                seat,
                "document.querySelector('#game-state') && document.querySelector('#game-state').dataset.screen === 'board'",
                90,
                "the board screen",
            )?;
        }
        Ok(())
    }

    pub(crate) fn wait_for_script(
        &self,
        seat: usize,
        expression: &str,
        timeout_secs: u64,
        what: &str,
    ) -> BrowserResult<String> {
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(timeout_secs))
            .unwrap_or_else(Instant::now);
        loop {
            match self.eval(seat, expression) {
                Ok(text)
                    if text != "null"
                        && (text == "true" || !text.is_empty() && text != "false") =>
                {
                    return Ok(text);
                }
                Ok(_) => {}
                Err(error) => {
                    if Instant::now() >= deadline {
                        let html = self
                            .eval(seat, "document.body.innerText.slice(0, 500)")
                            .unwrap_or_default();
                        return Err(Self::failed(format!(
                            "{what} never became true on seat {seat}: {error}; html={html:?}; {}",
                            self.elements_summary(seat)
                        )));
                    }
                }
            }
            if Instant::now() >= deadline {
                let html =
                    self.eval(seat, "document.body.innerText.slice(0, 500)").unwrap_or_default();
                return Err(Self::failed(format!(
                    "timeout waiting for {what} on seat {seat}; html={html:?}; {}",
                    self.elements_summary(seat)
                )));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    pub(crate) fn page_elements(
        &self,
        seat: usize,
    ) -> Result<Vec<testing::browser_battle::PageElement>, String> {
        let text = self.eval(
            seat,
            "JSON.stringify([...document.querySelectorAll('#elements > *')].map(e => ({name: e.getAttribute('aria-label') || '', place: e.dataset.place || '', card: e.dataset.card ? Number(e.dataset.card) : null, owner: e.dataset.owner || null, tapped: e.dataset.tapped === 'true', attacking: e.dataset.attacking === 'true', can_act: e.dataset.canAct === 'true', rect: (() => { const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; })()})))",
        )?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }

    pub(crate) fn wait_revision_timeout(
        &mut self,
        seat: usize,
        at_least: u64,
        timeout_secs: u64,
    ) -> bool {
        let deadline = Instant::now()
            .checked_add(Duration::from_secs(timeout_secs))
            .unwrap_or_else(Instant::now);
        loop {
            let current = self.revision(seat);
            self.revisions[seat] = current;
            if current >= at_least {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    pub(crate) fn wait_revision_both(&mut self, at_least: u64) -> BrowserResult<()> {
        self.wait_revision(0, at_least)?;
        self.wait_revision(1, at_least)
    }

    pub(crate) fn click_query_timeout(
        &self,
        query: &testing::browser_battle::ElementQuery,
        timeout_secs: u64,
    ) -> BrowserResult<()> {
        let found = self.find(query, timeout_secs)?;
        self.click_at(found.seat, found.x, found.y, &found.label, true)
    }

    pub(crate) fn player_label(seat: usize) -> &'static str {
        if seat == 0 { "Alice" } else { "Bob" }
    }

    pub(crate) fn portrait_name(viewer: usize, target_seat: usize) -> &'static str {
        if viewer == target_seat {
            "You"
        } else {
            "Opponent"
        }
    }

    pub(crate) fn describe(
        &self,
        recorded: &verdigris_rule_engine::testing::RecordedAction,
    ) -> String {
        let seat = self.seat_of(recorded.player).unwrap_or(0);
        let who = Self::player_label(seat).to_owned();
        match &recorded.action {
            actions::Action::PassPriority => format!("{who} passes"),
            actions::Action::Play(card) => format!("{who} plays {}", self.card_name(*card)),
            actions::Action::Cast { spell, .. } => {
                format!("{who} casts {}", self.card_name(*spell))
            }
            actions::Action::ActivateManaAbility { source, .. } => {
                format!("{who} taps {}", self.card_name(*source))
            }
            actions::Action::ActivateAbility { source, .. } => {
                format!("{who} activates {}", self.card_name(*source))
            }
            actions::Action::Choose(targets) => {
                let names: Vec<String> = targets
                    .iter()
                    .map(|target| {
                        self.seat_of(*target).map_or_else(
                            || self.card_name(*target),
                            |target_seat| Self::portrait_name(seat, target_seat).to_owned(),
                        )
                    })
                    .collect();
                format!("{who} chooses {}", names.join(", "))
            }
            actions::Action::DeclareAttackers(attackers) => {
                let names: Vec<String> =
                    attackers.iter().map(|card| self.card_name(*card)).collect();
                format!("{who} attacks with {}", names.join(" and "))
            }
            actions::Action::DeclareAttackersInBands { attackers, .. } => {
                let names: Vec<String> =
                    attackers.iter().map(|card| self.card_name(*card)).collect();
                format!("{who} attacks in bands with {}", names.join(" and "))
            }
            actions::Action::DeclareBlockers(blocks) => {
                let parts: Vec<String> = blocks
                    .iter()
                    .map(|block| {
                        format!(
                            "{} with {}",
                            self.card_name(block.attacker),
                            self.card_name(block.blocker)
                        )
                    })
                    .collect();
                format!("{who} blocks {}", parts.join(", "))
            }
            actions::Action::AssignCombatDamage(_) => format!("{who} assigns combat damage"),
            actions::Action::ChooseModes(modes) => format!("{who} chooses modes {modes:?}"),
            actions::Action::ChooseNumber(value) => format!("{who} chooses {value}"),
            actions::Action::Concede => format!("{who} concedes"),
            actions::Action::ChooseReplacement(index) => {
                format!("{who} chooses replacement {index}")
            }
            other => format!("{who} does {other:?}"),
        }
    }

    pub(crate) fn replay(
        &mut self,
        recorded: &[verdigris_rule_engine::testing::RecordedAction],
    ) -> BrowserResult<()> {
        let mut index = 0_usize;
        while index < recorded.len() {
            let step = &recorded[index];
            let seat = self.seat_of(step.player).ok_or_else(|| {
                Self::failed(format!("recorded player {:?} is not seated", step.player))
            })?;
            if matches!(step.action, actions::Action::PassPriority)
                && self
                    .eval(
                        seat,
                        "document.querySelector('#game-state')?.dataset.gameOver || ''",
                    )
                    .unwrap_or_default()
                    == "true"
            {
                index = index.saturating_add(1);
                continue;
            }
            self.note(self.describe(step));
            let is_pass = matches!(step.action, actions::Action::PassPriority);
            let has_declared_no_block = is_pass && self.declare_nothing(seat)?;
            let before = self.revision(seat);
            if self.perform(seat, step)? {
                bevy::log::debug!(seat, before, "battle: clicked");
                let target = before.saturating_add(1);
                let single_click = matches!(
                    step.action,
                    actions::Action::PassPriority
                        | actions::Action::Play(_)
                        | actions::Action::Cast { .. }
                        | actions::Action::Concede
                );
                let mut attempts = 0_u32;
                while !self.wait_revision_timeout(seat, target, 4) {
                    attempts = attempts.saturating_add(1);
                    if !single_click || attempts >= 5 {
                        self.wait_revision(seat, target)?;
                        break;
                    }
                    bevy::log::debug!(attempts, ?step, "battle: clicking again");
                    let _ = self.perform(seat, step)?;
                }
                self.wait_revision_both(target)?;
                bevy::log::debug!(target, "battle: both pages show it");
                self.expected_revision = target;
                let state = self.commander_state(seat).map_err(Self::failed)?;
                let other = 1_usize.saturating_sub(seat);
                if has_declared_no_block
                    && state["step"] == "DeclareBlockers"
                    && state["priority"] == other
                {
                    self.note(format!("{} passes again", Self::player_label(other)));
                    self.click_named_button(other, "Pass")?;
                    self.expected_revision = target.saturating_add(1);
                    self.wait_revision_both(self.expected_revision)?;
                }
            }
            std::thread::sleep(Duration::from_millis(if is_pass { 250 } else { 700 }));
            index = index.saturating_add(1);
        }
        Ok(())
    }

    pub(crate) fn assign_damage(
        &self,
        seat: usize,
        assignments: &[actions::DamageAssignment],
    ) -> BrowserResult<()> {
        for assignment in assignments {
            let receiver = self.seat_of(assignment.target).map_or_else(
                || self.card_name(assignment.target),
                |target_seat| Self::portrait_name(seat, target_seat).to_owned(),
            );
            let bits = assignment.target.to_bits();
            for _ in 0..12 {
                let minus = testing::browser_battle::ElementQuery::new(seat)
                    .place("button")
                    .named(&format!("{receiver} minus"))
                    .card_id(bits);
                if let Some(found) = self.find_optional(&minus, 2) {
                    self.click_at(found.seat, found.x, found.y, &found.label, false)?;
                } else {
                    let by_name = testing::browser_battle::ElementQuery::new(seat)
                        .place("button")
                        .named(&format!("{receiver} minus"));
                    self.click_query_timeout(&by_name, 10)?;
                }
            }
            for _ in 0..assignment.amount {
                let plus = testing::browser_battle::ElementQuery::new(seat)
                    .place("button")
                    .named(&format!("{receiver} plus"))
                    .card_id(bits);
                if let Some(found) = self.find_optional(&plus, 2) {
                    self.click_at(found.seat, found.x, found.y, &found.label, false)?;
                } else {
                    let by_name = testing::browser_battle::ElementQuery::new(seat)
                        .place("button")
                        .named(&format!("{receiver} plus"));
                    self.click_query_timeout(&by_name, 10)?;
                }
            }
        }
        self.click_named_button(seat, "Done")
    }

    pub(crate) fn flush_recorded(&mut self) -> BrowserResult<()> {
        let recorded = self.game.take_recorded_actions();
        if recorded.is_empty() {
            return Ok(());
        }
        self.replay(&recorded)
    }

    pub(crate) fn start_video(&mut self) {
        let pages = self.pages.clone();
        let recorder = testing::browser_battle::VideoRecorder::from_two_pages(
            &self.runtime,
            &pages,
            self.name.clone(),
        );
        self.video = Some(recorder);
    }

    pub(crate) fn commander_state(&self, seat: usize) -> Result<serde_json::Value, String> {
        let text = self.eval(
            seat,
            "JSON.stringify((() => { const s = document.querySelector('#game-state'); if (!s) return null; return {screen: s.dataset.screen, revision: Number(s.dataset.revision || 0), turn: Number(s.dataset.turn || 0), step: s.dataset.step || '', life: s.dataset.life || '', priority: s.hasAttribute('data-priority-seat') ? Number(s.dataset.prioritySeat) : null, active: s.hasAttribute('data-active-seat') ? Number(s.dataset.activeSeat) : null, your: s.hasAttribute('data-your-seat') ? Number(s.dataset.yourSeat) : null, over: s.dataset.gameOver === 'true', winner: s.hasAttribute('data-winner') ? Number(s.dataset.winner) : null}; })())",
        )?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }

    pub(crate) fn note(&self, text: String) {
        bevy::log::debug!(text, page = %self.commander_state(0).unwrap_or_default(), "battle: next step");
        if let Some(video) = &self.video {
            video.note(text);
        }
    }

    pub(crate) fn click_element(
        &self,
        seat: usize,
        element: &testing::browser_battle::PageElement,
        with_ring: bool,
    ) -> BrowserResult<()> {
        let [x, y, width, height] = element
            .rect
            .filter(|rect| rect[2] >= 10.0 && rect[3] >= 10.0)
            .ok_or_else(|| Self::failed(format!("{} has no place on the page", element.name)))?;
        self.click_at(
            seat,
            width.mul_add(0.5, x),
            f64::midpoint(y, (y + height).min(800.0)),
            &element.name,
            with_ring,
        )
    }

    pub(crate) fn wait_same_state(&self) -> BrowserResult<()> {
        let facts = |seat: usize| {
            self.commander_state(seat).map(|state| {
                [
                    state["revision"].clone(),
                    state["turn"].clone(),
                    state["step"].clone(),
                    state["life"].clone(),
                    state["over"].clone(),
                ]
            })
        };
        let deadline =
            Instant::now().checked_add(Duration::from_secs(10)).unwrap_or_else(Instant::now);
        loop {
            let (alice, bob) = (facts(0), facts(1));
            if alice.is_ok() && alice == bob {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Self::failed(format!(
                    "the pages disagree: Alice={alice:?} Bob={bob:?}"
                )));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    pub(crate) fn commander_costs() -> &'static std::collections::HashMap<String, (i32, bool)> {
        static COSTS: std::sync::OnceLock<std::collections::HashMap<String, (i32, bool)>> =
            std::sync::OnceLock::new();
        COSTS.get_or_init(|| {
            let mut map = std::collections::HashMap::new();
            for definition_ref in verdigris_rule_engine::testing::ALL_CARDS {
                let definition = (definition_ref.definition)();
                let land = definition.front().type_line.types.contains(&cards::CardType::Land);
                let value = i32::try_from(definition.front().cost.mana_value()).unwrap_or(0);
                for name in definition.names() {
                    let cards::CardName(text) = name;
                    map.insert(text.clone(), (value, land));
                }
            }
            map
        })
    }

    pub(crate) fn play_recorded(
        browser_battle: &mut Self,
        steps: impl IntoIterator<Item = verdigris_rule_engine::testing::TestPlayerActions>,
    ) -> BrowserResult<()> {
        browser_battle.game.play(steps)?;
        browser_battle.flush_recorded()?;
        browser_battle.compare()
    }

    pub(crate) fn start_video_if_missing(browser_battle: &mut Self) {
        if browser_battle.video.is_none() {
            browser_battle.start_video();
        }
    }

    pub(crate) fn flush_at_drop(browser_battle: &mut Self) {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = browser_battle.flush_recorded();
        }));
        if outcome.is_err() {
            eprintln!("browser-battle: flushing recorded actions at drop failed");
        }
    }

    pub(crate) fn finish_and_close_browser(browser_battle: &mut Self) {
        browser_battle.finish_video();
        for slot in &mut browser_battle.browsers {
            if let Some(mut browser) = slot.take() {
                let runtime = &browser_battle.runtime;
                runtime.block_on(async move {
                    let _ = browser.close().await;
                    let _ = browser.wait().await;
                });
            }
        }
    }

    pub(crate) fn shutdown_server(browser_battle: &mut Self) {
        browser_battle.server.request_shutdown();
        if let Some(handle) = browser_battle.server_handle.take() {
            handle.abort();
        }
    }

    pub(crate) async fn prepared_code(
        server: &Server,
        turn_number: u32,
        step: turns::Step,
        setups: [verdigris_rule_engine::testing::PlayerSetup; 2],
    ) -> String {
        let deadline =
            Instant::now().checked_add(Duration::from_secs(20)).unwrap_or_else(Instant::now);
        loop {
            if let Ok(found) = server.prepared_game_code(turn_number, step, setups.clone()) {
                break found;
            }
            if Instant::now() >= deadline {
                break String::new();
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }
}

#[rustfmt::skip]
impl BrowserBattle {
    pub(crate) fn find_optional(
        &self,
        query: &testing::browser_battle::ElementQuery,
        timeout_secs: u64,
    ) -> Option<testing::browser_battle::FoundElement> {
        self.find(query, timeout_secs).ok()
    }
    pub(crate) fn click_query(&self, query: &testing::browser_battle::ElementQuery) -> BrowserResult<()> {
        self.click_query_timeout(query, 25)
    }

    pub(crate) fn seat_of(&self, player: Entity) -> Option<usize> {
        self.players.iter().position(|candidate| Entity::from(*candidate) == player)
    }
    pub(crate) fn failed(message: impl Into<String>) -> verdigris_rule_engine::testing::PlayError {
        verdigris_rule_engine::testing::PlayError::OracleDisagreement(message.into())
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::TestResult;

    use crate::testing::browser_battle::BrowserBattle;

    #[test]
    fn test_usage() {
        let message = BrowserBattle::missing_page_message();
        assert!(message.contains("just server"));
        assert!(BrowserBattle::commander_costs()["Forest"].1);
        assert!(!BrowserBattle::commander_costs()["Grizzly Bears"].1);
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_blocked_creatures() -> TestResult {
        use verdigris_rule_engine::testing::blocked_creatures_deal_damage_to_each_other as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_unblocked_creature() -> TestResult {
        use verdigris_rule_engine::testing::unblocked_creature_deals_damage_to_the_defending_player as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_attacker_triggers_when_blocked() -> TestResult {
        use verdigris_rule_engine::testing::an_attacker_triggers_once_it_becomes_blocked as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_deathtouch() -> TestResult {
        use verdigris_rule_engine::testing::deathtouch_damage_destroys_a_larger_creature as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_lightning_bolt() -> TestResult {
        use verdigris_rule_engine::testing::lightning_bolt_marks_damage_and_destroys_the_creature as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_essence_scatter() -> TestResult {
        use verdigris_rule_engine::testing::essence_scatter_counters_a_creature_spell as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_negate() -> TestResult {
        use verdigris_rule_engine::testing::negate_counters_a_noncreature_spell as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_jump() -> TestResult {
        use verdigris_rule_engine::testing::jump_grants_flying_until_end_of_turn as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_archers() -> TestResult {
        use verdigris_rule_engine::testing::blocking_a_flying_creature_triggers_and_pumps_the_archers as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_red_elemental_blast() -> TestResult {
        use verdigris_rule_engine::testing::red_elemental_blast_counters_a_blue_spell_in_its_first_mode as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_divided_damage() -> TestResult {
        use verdigris_rule_engine::testing::a_blocked_creature_divides_its_damage_among_its_blockers as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_duel() -> TestResult {
        use verdigris_rule_engine::testing::duel as battle;
        battle::<BrowserBattle>()
    }

    #[test]
    #[ignore = "needs the built page, takes minutes: run only when asked for"]
    fn browser_battle_commander_game() -> TestResult {
        let mut battle = BrowserBattle::new_commander();
        battle.play_commander()?;
        Ok(())
    }
}
