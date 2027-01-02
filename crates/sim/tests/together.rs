//! Several players over bad lines, along the journeys of `playing-together@v1`.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "together", feature = "serde"))]

use std::collections::BTreeMap;
use std::time::Duration;

use rune_kit_extended_sim::together::{
    Changes, Client, Feed, MAX_LEAD, MAX_TURNS, Mirror, PlayerId, Said, Server, ToClient, ToServer,
    Turn,
};
use rune_kit_extended_sim::{Digest, Model, Random, Step};

const STEP: Duration = Duration::from_micros(16_667);

/// Figures on a line that walk while their key is held, collect a coin each step at a place of chance, and
/// push each other.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Yard {
    figures: BTreeMap<PlayerId, (f64, f64)>,
    wind: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Key {
    Walk(i8),
    Jump,
}

impl Model for Yard {
    type Command = Turn<Key>;
    type State = Yard;
    fn step(&mut self, step: &mut Step<'_, Turn<Key>>) {
        for turn in step.commands {
            match turn {
                Turn::Joined(player) => {
                    self.figures.insert(*player, (0.0, 0.0));
                }
                Turn::Left(player) => {
                    self.figures.remove(player);
                }
                Turn::Does(player, key) => {
                    let Some(figure) = self.figures.get_mut(player) else {
                        continue;
                    };
                    match key {
                        // What nobody may do is ignored by the model.
                        Key::Walk(way) => figure.1 = f64::from((*way).clamp(-1, 1)),
                        Key::Jump => figure.0 += 3.0,
                    }
                }
            }
        }
        self.wind = step.random.stream("wind").range(-0.01, 0.01);
        for figure in self.figures.values_mut() {
            figure.0 += figure.1 * 0.1 + self.wind;
        }
    }
    fn state(&self) -> Yard {
        self.clone()
    }
    fn digest(&self, digest: &mut Digest) {
        for (player, (at, walks)) in &self.figures {
            digest.u64(u64::from(player.0));
            digest.f64(*at);
            digest.f64(*walks);
        }
        digest.f64(self.wind);
    }
}

fn yard() -> Yard {
    Yard {
        figures: BTreeMap::new(),
        wind: 0.0,
    }
}

/// A line that loses, repeats and delays messages. They travel as text, as over a real network.
struct Line {
    random: Random,
    loss: f64,
    delay: (u64, u64),
    now: u64,
    under_way: Vec<(u64, String)>,
}

impl Line {
    fn new(seed: u64, loss: f64, delay: (u64, u64)) -> Line {
        let random = Random::new(seed);
        Line {
            random,
            loss,
            delay,
            now: 0,
            under_way: Vec::new(),
        }
    }

    fn put(&mut self, message: &impl serde::Serialize) {
        let text = serde_json::to_string(message).unwrap();
        for _ in 0..1 + usize::from(self.random.chance(self.loss / 2.0)) {
            if self.random.chance(self.loss) {
                continue;
            }
            let (low, high) = self.delay;
            let takes = low + self.random.below(high - low + 1);
            self.under_way.push((self.now + takes, text.clone()));
        }
    }

    fn take(&mut self) -> Vec<String> {
        self.now += 1;
        let now = self.now;
        let (there, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.under_way)
            .into_iter()
            .partition(|(at, _)| *at <= now);
        self.under_way = rest;
        there.into_iter().map(|(_, text)| text).collect()
    }
}

struct Place {
    client: Client<Yard, Key>,
    up: Line,
    down: Line,
    /// How much of a frame the clock of this computer is fast.
    drift: f64,
}

struct Net {
    server: Server<Yard, Key>,
    places: Vec<Place>,
    frame: u64,
}

impl Net {
    fn new(players: u32, loss: f64, delay: (u64, u64)) -> Net {
        let mut server = Server::new(yard(), STEP, 9).unwrap();
        let places = (1..=players)
            .map(|n| {
                server.join(PlayerId(n)).unwrap();
                Place {
                    client: Client::new(PlayerId(n)),
                    up: Line::new(u64::from(n), loss, delay),
                    down: Line::new(u64::from(n) + 50, loss, delay),
                    drift: f64::from(n % 3) * 0.01 - 0.01,
                }
            })
            .collect();
        Net {
            server,
            places,
            frame: 0,
        }
    }

    /// One frame of a sixtieth of a second on all computers. Every second one sends.
    fn frame(&mut self) {
        self.frame += 1;
        for place in &mut self.places {
            let player = place.client.player();
            for text in place.up.take() {
                let message: ToServer<Key> = serde_json::from_str(&text).unwrap();
                self.server.receive(player, message).unwrap();
            }
            for text in place.down.take() {
                let message: ToClient<Yard, Key> = serde_json::from_str(&text).unwrap();
                place.client.receive(message).unwrap();
            }
            place
                .client
                .advance(Duration::from_secs_f64((1.0 + place.drift) / 60.0));
            if self.frame.is_multiple_of(2) {
                if let Some(message) = place.client.outgoing() {
                    place.up.put(&message);
                }
                if let Some(message) = self.server.outgoing(player) {
                    place.down.put(&message);
                }
            }
        }
        self.server.advance(STEP);
    }

    /// The players press keys by chance.
    fn play(&mut self, frames: u64, seed: u64) {
        let mut random = Random::new(seed);
        for _ in 0..frames {
            for place in &mut self.places {
                if random.chance(0.05) && place.client.is_ready() {
                    let keys = [Key::Walk(1), Key::Walk(0), Key::Walk(-1), Key::Jump];
                    place.client.send(*random.pick(&keys).unwrap()).unwrap();
                }
            }
            self.frame();
        }
    }
}

#[test]
fn plt001_all_players_come_to_the_state_of_the_server() {
    for (loss, delay) in [(0.0, (0, 0)), (0.05, (2, 5)), (0.3, (4, 12))] {
        let mut net = Net::new(4, loss, delay);
        net.play(900, 3);
        for place in &mut net.places {
            // The clients compare with the server at each message.
            let status = place.client.status();
            assert!(!status.lost && status.welcomes == 1, "{status:?}");
            assert!(status.lead <= MAX_LEAD);
            let last = net.server.outgoing(place.client.player()).unwrap();
            place.client.receive(last).unwrap();
            let (tick, model) = place.client.confirmed().unwrap();
            assert_eq!(tick, net.server.latest().tick);
            assert_eq!(model, net.server.model());
        }
    }
}

#[test]
fn plt002_a_command_shows_at_once_and_is_not_taken_back() {
    let mut net = Net::new(2, 0.0, (3, 3));
    for _ in 0..240 {
        net.frame();
    }
    let before = net.places[0].client.status().corrections;
    let at = |net: &Net| net.places[0].client.latest().unwrap().state.figures[&PlayerId(1)].0;
    let stood = at(&net);
    net.places[0].client.send(Key::Jump).unwrap();
    net.frame();
    net.frame();
    assert!(at(&net) - stood > 2.5, "the player sees it at once");
    let server = net.server.model().figures[&PlayerId(1)].0;
    assert!(server < 2.0, "the server does not know yet");
    for _ in 0..60 {
        net.frame();
    }
    assert_eq!(net.places[0].client.status().corrections, before);
    // The other one sees it later, by a correction.
    assert!(net.places[1].client.status().corrections >= 1);
    assert!(net.places[1].client.take_correction().is_some());
}

#[test]
fn plt003_the_lead_follows_the_line() {
    let lead = |delay| {
        let mut net = Net::new(1, 0.02, delay);
        net.play(600, 1);
        let status = net.places[0].client.status();
        assert!(!status.waiting, "{status:?}");
        status.lead
    };
    let (near, far) = (lead((1, 2)), lead((10, 12)));
    assert!((2..=14).contains(&near), "{near}");
    assert!((20..=45).contains(&far), "{far}");
}

#[test]
fn plt004_who_comes_later_and_who_goes() {
    let mut net = Net::new(2, 0.1, (2, 4));
    net.play(300, 5);
    net.server.join(PlayerId(7)).unwrap();
    net.places.push(Place {
        client: Client::new(PlayerId(7)),
        up: Line::new(70, 0.1, (2, 4)),
        down: Line::new(71, 0.1, (2, 4)),
        drift: 0.0,
    });
    net.play(200, 6);
    assert_eq!(
        net.places[2].client.latest().unwrap().state.figures.len(),
        3
    );
    net.server.leave(PlayerId(2)).unwrap();
    net.places.remove(1);
    net.play(100, 7);
    assert_eq!(
        net.places[1].client.latest().unwrap().state.figures.len(),
        2
    );
    assert_eq!(
        net.server.leave(PlayerId(2)).unwrap_err().code(),
        "unknown_id"
    );
    assert_eq!(
        net.server.join(PlayerId(7)).unwrap_err().code(),
        "duplicate_id"
    );
}

#[test]
fn plt005_after_a_long_break_the_whole_state_comes_again() {
    let mut net = Net::new(2, 0.0, (2, 2));
    net.play(120, 1);
    // A tunnel of 15 seconds: nothing arrives.
    (net.places[0].up.loss, net.places[0].down.loss) = (1.0, 1.0);
    for _ in 0..900 {
        net.frame();
    }
    let status = net.places[0].client.status();
    assert!(status.waiting && status.lead <= MAX_LEAD, "{status:?}");
    (net.places[0].up.loss, net.places[0].down.loss) = (0.0, 0.0);
    net.play(240, 2);
    let status = net.places[0].client.status();
    assert!(
        !status.waiting && !status.lost && status.welcomes == 2,
        "{status:?}"
    );
}

#[test]
fn plt006_a_copy_that_went_astray_is_found_and_replaced() {
    let mut server = Server::new(yard(), STEP, 1).unwrap();
    let one = PlayerId(1);
    server.join(one).unwrap();
    let mut client: Client<Yard, Key> = Client::new(one);
    client.receive(server.outgoing(one).unwrap()).unwrap();
    for turn in 0..200 {
        client.advance(STEP);
        server.advance(STEP);
        if let Some(message) = client.outgoing() {
            server.receive(one, message).unwrap();
        }
        if let Some(mut message) = server.outgoing(one) {
            if let (50, ToClient::Ticks(ticks)) = (turn, &mut message) {
                // As if this computer had computed differently.
                ticks.digest ^= 1;
            }
            client.receive(message).unwrap();
        }
        assert_eq!(
            client.status().lost,
            (50..=60).contains(&turn) && client.status().welcomes == 1
        );
    }
    assert_eq!(client.status().welcomes, 2);
}

/// A server and one client without a line between them.
fn exchange(server: &mut Server<Yard, Key>, client: &mut Client<Yard, Key>) {
    let player = client.player();
    if let Some(message) = server.outgoing(player) {
        client.receive(message).unwrap();
    }
    if let Some(message) = client.outgoing() {
        server.receive(player, message).unwrap();
    }
    client.advance(STEP);
    server.advance(STEP);
}

fn place(client: &Client<Yard, Key>) -> f64 {
    client.latest().unwrap().state.figures[&client.player()].0
}

#[test]
fn plt004_a_late_message_from_before_does_not_count_after_coming_back() {
    let one = PlayerId(1);
    let mut server = Server::new(yard(), STEP, 9).unwrap();
    server.join(one).unwrap();
    let mut old = Client::new(one);
    for _ in 0..300 {
        exchange(&mut server, &mut old);
    }
    let late = old.outgoing().unwrap();
    server.leave(one).unwrap();
    server.join(one).unwrap();
    let mut new: Client<Yard, Key> = Client::new(one);
    server.receive(one, late).unwrap();
    exchange(&mut server, &mut new);
    assert!(new.is_ready());
    new.send(Key::Jump).unwrap();
    for _ in 0..10 {
        exchange(&mut server, &mut new);
    }
    assert!(server.latest().state.figures[&one].0 > 2.5, "it jumped");
}

#[test]
fn plt004_the_same_client_comes_back_and_nothing_happens_twice() {
    let one = PlayerId(1);
    let mut server = Server::new(yard(), STEP, 9).unwrap();
    server.join(one).unwrap();
    let mut client = Client::new(one);
    for frame in 0..100 {
        exchange(&mut server, &mut client);
        if frame == 50 {
            client.send(Key::Jump).unwrap();
        }
    }
    // This one is lost with the connection.
    client.send(Key::Jump).unwrap();
    server.leave(one).unwrap();
    server.join(one).unwrap();
    for frame in 0..100 {
        exchange(&mut server, &mut client);
        if frame == 50 {
            client.send(Key::Jump).unwrap();
        }
    }
    let at = server.latest().state.figures[&one].0;
    assert!((at - 3.0).abs() < 1.5, "one jump since coming back: {at}");
    assert_eq!(client.status().welcomes, 2);
}

#[test]
fn plt006_own_commands_still_show_after_the_whole_state_came_again() {
    let one = PlayerId(1);
    let mut server = Server::new(yard(), STEP, 9).unwrap();
    server.join(one).unwrap();
    let mut client = Client::new(one);
    for _ in 0..100 {
        exchange(&mut server, &mut client);
    }
    client.send(Key::Jump).unwrap();
    client.advance(STEP);
    server.advance(STEP);
    assert!(place(&client) > 2.0);
    let mut wrong = server.outgoing(one).unwrap();
    if let ToClient::Ticks(ticks) = &mut wrong {
        ticks.digest ^= 1;
    }
    client.receive(wrong).unwrap();
    assert!(client.status().lost);
    server.receive(one, client.outgoing().unwrap()).unwrap();
    let welcome = server.outgoing(one).unwrap();
    assert!(matches!(welcome, ToClient::Welcome(_)));
    client.receive(welcome).unwrap();
    for _ in 0..8 {
        assert!(place(&client) > 2.0, "{}", place(&client));
        exchange(&mut server, &mut client);
    }
}

#[test]
fn plt011_impossible_numbers_in_a_whole_state() {
    let welcome = |from: &str, to: &str| -> ToClient<Yard, Key> {
        let mut server: Server<Yard, Key> = Server::new(yard(), STEP, 9).unwrap();
        server.join(PlayerId(1)).unwrap();
        let text = serde_json::to_string(&server.outgoing(PlayerId(1)).unwrap()).unwrap();
        assert!(text.contains(from), "{text}");
        serde_json::from_str(&text.replacen(from, to, 1)).unwrap()
    };
    for tick in [u64::MAX, u64::MAX - 30, u64::MAX / 2 + 1] {
        let mut client: Client<Yard, Key> = Client::new(PlayerId(1));
        let message = welcome("\"tick\":0", &format!("\"tick\":{tick}"));
        assert_eq!(
            client.receive(message).unwrap_err().code(),
            "invalid_message"
        );
        assert!(!client.is_ready());
    }
    let mut client: Client<Yard, Key> = Client::new(PlayerId(1));
    let message = welcome("\"heard\":0", "\"heard\":4294967295");
    client.receive(message).unwrap();
    assert_eq!(client.send(Key::Jump).unwrap_err().code(), "limit_exceeded");
    client.advance(STEP);
    assert!(client.outgoing().unwrap().commands.is_empty());
}

#[test]
fn plt012_a_message_to_a_player_has_a_limit() {
    let mut server = Server::new(yard(), STEP, 9).unwrap();
    for n in 1..=60 {
        server.join(PlayerId(n)).unwrap();
    }
    let mut clients: Vec<_> = (1..=60).map(|n| Client::new(PlayerId(n))).collect();
    for client in &mut clients {
        exchange(&mut server, client);
    }
    // All but the first do a lot; the first says nothing for a while.
    for _ in 0..60 {
        for client in &mut clients[1..] {
            for _ in 0..8 {
                let _ = client.send(Key::Walk(1));
            }
            if let Some(message) = client.outgoing() {
                server.receive(client.player(), message).unwrap();
            }
            client.advance(STEP);
            if let Some(message) = server.outgoing(client.player()) {
                client.receive(message).unwrap();
            }
        }
        match server.outgoing(PlayerId(1)) {
            Some(ToClient::Ticks(ticks)) => assert!(ticks.turns.len() <= MAX_TURNS),
            Some(ToClient::Welcome(_)) => return,
            None => {}
        }
        server.step();
    }
    panic!("the whole state never came");
}

#[test]
fn plt010_nothing_in_a_message_of_a_player_is_trusted() {
    let mut server = Server::new(yard(), STEP, 1).unwrap();
    let one = PlayerId(1);
    server.join(one).unwrap();
    server.outgoing(one).unwrap();
    server.step();
    let message = |number, confirmed, tick, first, commands: Vec<Said<Key>>| ToServer {
        welcome: 1,
        number,
        confirmed,
        tick,
        first,
        commands,
        lost: false,
    };
    let jump = |tick| Said {
        tick,
        command: Key::Jump,
    };
    let code = |r: Result<(), rune_kit_extended_sim::SimError>| r.unwrap_err().code();
    let many = vec![jump(1); 65];
    assert_eq!(
        code(server.receive(one, message(1, 0, 1, 1, many))),
        "limit_exceeded"
    );
    assert_eq!(
        code(server.receive(one, message(1, 99, 1, 1, vec![]))),
        "invalid_message"
    );
    let other = server.receive(PlayerId(2), message(1, 0, 1, 1, vec![]));
    assert_eq!(code(other), "unknown_id");
    // A command for a step at the end of time comes soon, one with a wrong number never.
    server
        .receive(one, message(1, 0, u64::MAX, 1, vec![jump(u64::MAX)]))
        .unwrap();
    server
        .receive(one, message(2, 0, 0, u32::MAX, vec![jump(0); 3]))
        .unwrap();
    for _ in 0..=MAX_LEAD {
        server.step();
    }
    let at = server.model().figures[&one].0;
    assert!((2.0..4.0).contains(&at), "{at}");
    // A flood of commands waits: 16 in a step.
    let first = |n: u32| message(3 + n, 0, 0, 2 + n * 64, vec![jump(0); 64]);
    for n in 0..8 {
        server.receive(one, first(n)).unwrap();
    }
    let before = server.model().figures[&one].0;
    server.step();
    let now = server.model().figures[&one].0;
    assert!((now - before - 48.0).abs() < 0.1, "{}", now - before);
}

#[test]
fn plt011_a_client_checks_what_comes_from_the_server() {
    let mut server = Server::new(yard(), STEP, 1).unwrap();
    let one = PlayerId(1);
    server.join(one).unwrap();
    let mut client: Client<Yard, Key> = Client::new(one);
    assert_eq!(client.send(Key::Jump).unwrap_err().code(), "not_joined");
    assert!(client.outgoing().is_none());
    let ToClient::Welcome(mut welcome) = server.outgoing(one).unwrap() else {
        panic!("the first message is the whole state");
    };
    let good = welcome.clone();
    welcome.model.wind = 5.0;
    let refused = client.receive(ToClient::Welcome(welcome));
    assert_eq!(refused.unwrap_err().code(), "invalid_message");
    client.receive(ToClient::Welcome(good)).unwrap();
    server.receive(one, client.outgoing().unwrap()).unwrap();
    server.step();
    let Some(ToClient::Ticks(ticks)) = server.outgoing(one) else {
        panic!("then come the steps");
    };
    for wrong in 0..4 {
        let mut ticks = ticks.clone();
        match wrong {
            0 => ticks.until = u64::MAX,
            1 => (ticks.after, ticks.until) = (5, 4),
            2 => ticks.turns = vec![(7, Turn::Left(one))],
            _ => ticks.done = 1,
        }
        let refused = client.receive(ToClient::Ticks(ticks));
        assert_eq!(refused.unwrap_err().code(), "invalid_message");
    }
    client.receive(ToClient::Ticks(ticks)).unwrap();
}

#[test]
fn plt020_a_player_gets_only_what_is_near_and_only_what_changed() {
    let mut random = Random::new(4);
    // 2,000 birds that fly about; a player sees those within 50 metres.
    let mut birds: Vec<(f64, f64)> = (0..2000)
        .map(|_| (random.range(0.0, 1000.0), random.range(-2.0, 2.0)))
        .collect();
    let (mut feed, mut mirror) = (Feed::new(), Mirror::<u32, f64>::new());
    let (mut up, mut down) = (Line::new(1, 0.2, (1, 4)), Line::new(2, 0.2, (1, 4)));
    let mut largest = 0;
    for tick in 1..=300_u64 {
        for (at, speed) in &mut birds {
            // Most of them sit.
            *at += if *speed > 1.0 { *speed } else { 0.0 };
        }
        let near = (0_u32..)
            .zip(&birds)
            .filter(|(_, b)| (b.0 - 500.0).abs() < 50.0);
        feed.show(tick, near.map(|(n, b)| (n, b.0))).unwrap();
        let changes: Changes<u32, f64> = feed.outgoing().unwrap();
        if tick > 30 {
            largest = largest.max(changes.shown.len());
        }
        down.put(&changes);
        for text in down.take() {
            mirror
                .receive(serde_json::from_str(&text).unwrap())
                .unwrap();
        }
        if let Some(tick) = mirror.confirmed() {
            let seen = mirror.latest().unwrap();
            assert!(seen.values().all(|at| (at - 500.0).abs() < 50.0));
            assert!(tick <= 300);
            up.put(&tick);
        }
        for text in up.take() {
            feed.confirm(serde_json::from_str(&text).unwrap());
        }
    }
    assert!((1..120).contains(&largest), "{largest} of about 200");
    let latest = mirror.confirmed().unwrap() as f64;
    let part = mirror.around(latest - 2.5).unwrap().part;
    assert!((0.0..=1.0).contains(&part));
}

#[test]
fn plt021_a_feed_and_a_mirror_keep_their_limits() {
    let mut feed: Feed<u32, u8> = Feed::new();
    assert!(feed.outgoing().is_none());
    assert_eq!(
        feed.show(1, (0..30_000).map(|n| (n, 0)))
            .unwrap_err()
            .code(),
        "limit_exceeded"
    );
    feed.show(1, [(1, 1), (2, 1)]).unwrap();
    assert_eq!(feed.show(1, []).unwrap_err().code(), "invalid_message");
    let mut mirror = Mirror::new();
    assert!(mirror.receive(feed.outgoing().unwrap()).unwrap());
    feed.confirm(1);
    feed.confirm(77);
    feed.show(2, [(1, 1)]).unwrap();
    let next = feed.outgoing().unwrap();
    assert_eq!(
        (next.base, &next.shown, &next.gone),
        (Some(1), &vec![], &vec![2])
    );
    // Somebody else, who never had the base, waits for the next message.
    assert!(!Mirror::new().receive(next.clone()).unwrap());
    assert!(mirror.receive(next.clone()).unwrap());
    assert!(!mirror.receive(next).unwrap(), "it came twice");
    // Nobody confirms any more: everything comes anew.
    for tick in 3..60 {
        feed.show(tick, [(1, 1)]).unwrap();
    }
    assert_eq!(feed.outgoing().unwrap().base, None);
}

/// A game of physics: whoever joins gets a ball, and its command pushes it.
#[cfg(feature = "physics-2d")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Pit(rune_kit_extended_sim::physics::d2::World<u32>);

#[cfg(feature = "physics-2d")]
impl Model for Pit {
    type Command = Turn<[f32; 2]>;
    type State = Vec<[f32; 2]>;
    fn step(&mut self, step: &mut Step<'_, Turn<[f32; 2]>>) {
        use rune_kit_extended_sim::physics::d2::{Body, Shape};
        for turn in step.commands {
            let _ = match turn {
                Turn::Joined(player) => {
                    let ball = Body::dynamic(Shape::Ball { radius: 0.5 });
                    self.0.insert(player.0, ball.at([0.0, 4.0]))
                }
                Turn::Left(player) => self.0.remove(&player.0),
                Turn::Does(player, push) => self.0.push(&player.0, *push),
            };
        }
        self.0.step();
    }
    fn state(&self) -> Vec<[f32; 2]> {
        self.0.placements().map(|(_, place)| place.at).collect()
    }
    fn digest(&self, digest: &mut Digest) {
        self.0.digest(digest);
    }
}

#[cfg(feature = "physics-2d")]
#[test]
fn plt007_a_player_joins_a_running_game_of_physics() {
    use rune_kit_extended_sim::physics::d2::{Body, Shape, SoftBody, World};
    let mut world = World::new([0.0, -9.81], STEP).unwrap();
    let floor = Shape::Box { half: [20.0, 0.5] };
    world
        .insert(900, Body::fixed(floor).at([0.0, -0.5]))
        .unwrap();
    let cushion = SoftBody::block([1.5, 0.5], 0.25).mass(3.0);
    world.insert_soft(901, cushion.at([0.0, 1.0])).unwrap();
    let mut server = Server::new(Pit(world), STEP, 3).unwrap();
    let mut clients: Vec<Client<Pit, [f32; 2]>> = Vec::new();
    for frame in 0..600_u32 {
        if frame == 0 || frame == 200 {
            let player = PlayerId(clients.len() as u32 + 1);
            server.join(player).unwrap();
            clients.push(Client::new(player));
        }
        for client in &mut clients {
            if client.is_ready() && frame.is_multiple_of(50) {
                client.send([0.3, 1.0]).unwrap();
            }
            client.advance(STEP);
            if let Some(message) = client.outgoing() {
                server.receive(client.player(), message).unwrap();
            }
            if let Some(message) = server.outgoing(client.player()) {
                let text = serde_json::to_string(&message).unwrap();
                client
                    .receive(serde_json::from_str(&text).unwrap())
                    .unwrap();
            }
        }
        server.advance(STEP);
    }
    for client in &clients {
        let status = client.status();
        assert!(client.is_ready() && !status.lost);
        assert_eq!(status.welcomes, 1, "the copy never went astray");
    }
}
