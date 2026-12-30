//! Guest side of the wasm-mill trial: what a plugin author writes, plus the
//! hand-written wire shim the host calls. No serde, no wasm-bindgen: the few
//! bytes are encoded by hand below (see the trial report for the layout).
//!
//! Wire layout, all little-endian `u32`s:
//! input:  `switch, count, (player_handle, amount) * count`
//! output: `count, (kind=1, from_player, amount, dest_zone, dest_player) * count`
//! Zone codes: 1 library, 2 hand, 3 battlefield, 4 graveyard, 5 exile,
//! 6 stack, 7 command. Player handles are numbers the host handed out.

#[derive(Clone, Copy)]
pub struct Player(pub u32);

#[derive(Clone, Copy)]
pub struct Mill {
    pub player: Player,
    pub amount: u32,
}

pub struct Events {
    mills: Vec<Mill>,
}

pub trait EventList: Sized {
    fn take(events: &Events) -> Vec<Self>;
}

impl EventList for Mill {
    fn take(events: &Events) -> Vec<Self> {
        events.mills.clone()
    }
}

impl Events {
    pub fn resolve<E: EventList>(&mut self) -> Vec<E> {
        E::take(self)
    }
}

#[derive(Clone, Copy)]
pub struct ZoneDest {
    pub zone: u32,
    pub owner: Player,
}

#[derive(Clone, Copy)]
pub struct OwnedZone(pub u32);

pub const LIBRARY: OwnedZone = OwnedZone(1);
pub const HAND: OwnedZone = OwnedZone(2);
pub const BATTLEFIELD: OwnedZone = OwnedZone(3);
pub const GRAVEYARD: OwnedZone = OwnedZone(4);
pub const EXILE: OwnedZone = OwnedZone(5);
pub const STACK: OwnedZone = OwnedZone(6);
pub const COMMAND: OwnedZone = OwnedZone(7);

impl OwnedZone {
    pub fn of(self, player: Player) -> ZoneDest {
        ZoneDest {
            zone: self.0,
            owner: player,
        }
    }
}

pub struct Top(pub u32);

pub fn top(count: u32) -> Top {
    Top(count)
}

pub enum PutObjects {
    TopOf { zone: ZoneDest, count: u32 },
}

impl Top {
    pub fn of(self, zone: ZoneDest) -> PutObjects {
        PutObjects::TopOf {
            zone,
            count: self.0,
        }
    }
}

pub struct Put(pub PutObjects);

pub fn put(objects: PutObjects) -> Put {
    Put(objects)
}

#[derive(Clone, Copy)]
pub enum Action {
    PutTop {
        from: Player,
        amount: u32,
        zone: u32,
        owner: Player,
    },
}

#[derive(Default)]
pub struct Outcome {
    pub actions: Vec<Action>,
}

impl Put {
    pub fn into(self, zone: ZoneDest) -> Outcome {
        match self.0 {
            PutObjects::TopOf { zone: from, count } => Outcome {
                actions: vec![Action::PutTop {
                    from: from.owner,
                    amount: count,
                    zone: zone.zone,
                    owner: zone.owner,
                }],
            },
        }
    }
}

impl FromIterator<Outcome> for Outcome {
    fn from_iter<T: IntoIterator<Item = Outcome>>(iter: T) -> Self {
        let mut actions = Vec::new();
        for outcome in iter {
            actions.extend(outcome.actions);
        }
        Outcome { actions }
    }
}

/// The rule an author writes. Mill, but into exile.
pub fn mill_into_exile(mut events: Events) -> Outcome {
    events
        .resolve::<Mill>()
        .into_iter()
        .map(|mill| put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player)))
        .collect()
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    let slice = bytes.get(at..at + 4).unwrap_or(&[0, 0, 0, 0]);
    u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

#[no_mangle]
pub extern "C" fn verdigris_alloc(len: u32) -> u32 {
    let layout = std::alloc::Layout::from_size_align((len as usize).max(1), 8)
        .unwrap_or(std::alloc::Layout::new::<u8>());
    let ptr = unsafe { std::alloc::alloc(layout) };
    ptr as u32
}

#[no_mangle]
pub extern "C" fn verdigris_run(ptr: u32, len: u32) -> u64 {
    // Trial switch, host-supplied for the misbehaving-plugin tests only:
    // 0 run the rule, 1 loop forever, 2 panic, 3 return an unknown player,
    // 4 allocate far more memory than the host allows.
    let input = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let switch = read_u32(input, 0);
    let count = read_u32(input, 4) as usize;
    let mut mills = Vec::new();
    for index in 0..count {
        let at = 8 + index * 8;
        mills.push(Mill {
            player: Player(read_u32(input, at)),
            amount: read_u32(input, at + 4),
        });
    }
    match switch {
        1 => loop {
            std::hint::spin_loop();
        },
        2 => panic!("guest panic (trial switch 2)"),
        4 => {
            // 64 MiB, four times the host’s 16 MiB memory limit.
            let huge = vec![1_u8; 64 * 1024 * 1024];
            std::hint::black_box(huge.iter().sum::<u8>());
        }
        _ => {}
    }
    let mut outcome = mill_into_exile(Events { mills });
    if switch == 3 {
        for action in &mut outcome.actions {
            let Action::PutTop { owner, .. } = action;
            *owner = Player(424242);
        }
    }
    let mut out: Vec<u8> = Vec::new();
    push_u32(&mut out, outcome.actions.len() as u32);
    for action in &outcome.actions {
        match *action {
            Action::PutTop {
                from,
                amount,
                zone,
                owner,
            } => {
                push_u32(&mut out, 1);
                push_u32(&mut out, from.0);
                push_u32(&mut out, amount);
                push_u32(&mut out, zone);
                push_u32(&mut out, owner.0);
            }
        }
    }
    let out_len = out.len() as u64;
    let boxed = out.into_boxed_slice();
    let out_ptr = Box::leak(boxed).as_ptr() as u64;
    out_ptr | (out_len << 32)
}
