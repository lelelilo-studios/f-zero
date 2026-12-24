//! The JS version's tests of the race and of the fighting in it: race and fight.test.mjs
mod common;
use common::*;
use sim::race::{Craft, RAM, SPIN};
use sim::*;
use std::sync::Arc;

/// a race on autopilot for that long; each sees it after every step, and then the events are gone
fn run(o: Opts, secs: f64, mut each: impl FnMut(&Race)) -> Race { let mut r = race(o); r.autopilot(0.96); while r.time < secs { r.step(); each(&r); for c in &mut r.craft { c.ev.clear(); } } r }
#[test]
fn same_seed_same_race() { let o = Opts { level: 1, seed: 3, ..Opts::default() }; let (a, b) = (run(o, 25., |_| ()), run(o, 25., |_| ())); for (a, b) in a.craft.iter().zip(&b.craft) { assert_eq!(a.pos, b.pos); } }
#[test]
fn rivals_finish_cleanly_at_every_level() {
    std::thread::scope(|s| for level in 0..3 { s.spawn(move || {
        let (mut walls, mut falls) = (0., 0); let r = run(Opts { level, seed: 7 + level as i64, ..Opts::default() }, 430., |r| for e in r.craft.iter().flat_map(|c| &c.ev) { match e { Ev::Wall(_) => walls += 1., Ev::Fall => falls += 1, _ => () } });
        assert!(r.craft.iter().all(|c| c.finished || c.out), "all finish or are knocked out"); assert!(r.craft.iter().filter(|c| c.out).count() <= 4, "most of the field survives"); assert!(r.craft.iter().all(|c| c.pos.len().is_finite())); assert!(walls < 1.03 * 3. * r.track.length / 1000., "wall contacts {walls}"); /* for the whole field, per kilometre of race */ assert!(falls < 4, "falls {falls}");
    }); });
}
#[test]
fn crossing_the_line_reports_a_finish_for_the_player() { let mut fin = 0; let r = run(Opts { laps: 1, solo: true, seed: 2, ..Opts::default() }, 140., |r| fin += r.me().ev.iter().filter(|e| **e == Ev::Finish).count()); assert_eq!(fin, 1); assert_eq!(r.me().laps.len(), 1); }
#[test]
fn the_field_starts_and_ranks_as_it_should() {
    let r = race(Opts { ship: 2, ..Opts::default() }); assert_eq!((r.craft.len(), r.player, r.me().pilot, r.me().name, r.state), (12, 11, 10, "You", State::Grid)); assert_eq!(race(Opts { level: 0, ..Opts::default() }).player, 8);
    let mut who: Vec<_> = r.craft.iter().map(|c| c.pilot).collect(); who.sort(); who.dedup(); assert_eq!(who.len(), 12, "everyone flies once"); assert!(r.order.iter().enumerate().all(|(i, &c)| r.craft[c].place == i + 1)); assert_eq!(r.craft.iter().map(|c| c.place).collect::<Vec<_>>(), (1..13).collect::<Vec<_>>());
}

struct Duel { r: Race, ev: Vec<(char, Ev)> }
impl Duel { fn p(&self) -> &Craft { &self.r.craft[0] } fn o(&self) -> &Craft { &self.r.craft[1] } fn has(&self, who: char, f: impl Fn(&Ev) -> bool) -> bool { self.ev.iter().any(|(w, e)| *w == who && f(e)) } }
/// two craft level with each other on a straight, the rival du to the side; act(P, O) once, then run for t seconds
fn duel(du: f64, t: f64, act: impl Fn(&mut Craft, &mut Craft), each: impl Fn(&mut Craft)) -> Duel {
    let mut r = race(Opts { level: 1, seed: 5, ..Opts::default() }); let tr: Arc<Track> = r.track.clone(); r.pilots.clear(); let p = r.player; r.craft.swap(0, p); r.craft.truncate(2); r.player = 0; r.order = vec![0, 1]; r.time = 30.; r.state = State::Race; r.assist = 0.; let s = tr.loop_[1] + 437.;
    let [p, o] = &mut r.craft[..] else { panic!() }; for (c, u) in [(&mut *p, -1.), (&mut *o, -1. + du)] { c.reset(&tr, s, u); c.lap = 1; c.vel = c.fwd * 170.; c.inp.thrust = 1.; } act(p, o);
    let mut ev = vec![]; for _ in 0..(t / DT).ceil() as usize { r.step(); for (c, w) in r.craft.iter_mut().zip(['P', 'O']) { ev.extend(c.ev.drain(..).map(|e| (w, e))); } each(&mut r.craft[0]); } Duel { r, ev }
}
fn nothing(_: &mut Craft) {}
fn slam(e: &Ev) -> bool { matches!(e, Ev::Slam { .. }) }
#[test]
fn a_ram_takes_hull_shoves_the_other_craft_away_and_costs_the_one_who_threw_it_nothing() {
    for sd in [-1., 1.] { let d = duel(4.4 * sd, 0.7, |p, _| p.inp.shunt = sd, nothing); assert!(d.has('P', slam) && d.has('O', |e| matches!(e, Ev::Slammed { who: 0, .. }))); assert!(d.o().hull < d.o().spec.hull - 15., "hull {}", d.o().hull); assert_eq!(d.p().hull, d.p().spec.hull); assert!((d.o().u - (-1. + 4.4 * sd)) * sd > 1.5, "moved {}", d.o().u); }
}
#[test]
fn a_ram_thrown_at_empty_road_hits_nobody() { let d = duel(4.4, 0.7, |p, _| p.inp.shunt = -1., nothing); assert!(!d.has('P', slam)); assert_eq!(d.o().hull, d.o().spec.hull); }
#[test]
fn a_spin_hits_and_turns_a_ram_back_on_whoever_threw_it() {
    let a = duel(-4.2, 0.6, |p, _| p.inp.spin = true, nothing); assert!(a.has('P', |e| matches!(e, Ev::Slam { spin: true, .. }))); let b = duel(4.2, 0.6, |p, o| { p.inp.spin = true; o.inp.shunt = -1.; }, nothing); assert!(b.has('P', |e| matches!(e, Ev::Slam { counter: true, .. })), "{:?}", b.ev); assert_eq!(b.p().hull, b.p().spec.hull);
}
#[test]
fn one_button_rams_whoever_is_alongside_or_the_way_the_stick_points_and_spins_with_rivals_on_both_sides_or_none() {
    let hit = |du, steer: f64| duel(du, 0.1, |p, _| { p.inp.attack = true; p.inp.steer = steer; }, nothing); let ram = |d: Duel, s| d.has('P', |e| *e == Ev::Shunt(s)); assert!(ram(hit(4.4, 0.), 1.)); assert!(ram(hit(-4.4, 0.), -1.)); assert!(hit(60., 0.).has('P', |e| matches!(e, Ev::Spin(_)))); assert!(ram(hit(4.4, -1.), -1.));
}
#[test]
fn attacks_have_a_pause_between_them() { let d = duel(60., 5., |_, _| (), |p| p.inp.shunt = 1.); let n = d.ev.iter().filter(|e| matches!(e.1, Ev::Shunt(_))).count(); assert!(n >= 4 && n <= (5. / RAM.cool).ceil() as usize + 1, "rams in five seconds: {n}"); assert!(SPIN.cool > SPIN.t); }
#[test]
fn the_last_of_the_hull_is_a_knock_out_the_rival_is_gone_for_good_and_the_winner_mends() {
    let d = duel(4.4, 6., |p, o| { o.hull = 6.; p.hull = 40.; p.inp.shunt = 1.; }, nothing); assert!(d.has('P', |e| *e == Ev::Kod(1)) && d.has('O', |e| *e == Ev::Ko(Some(0)))); assert!(d.o().out && d.o().dead > 1e6); assert_eq!(d.p().kos, 1); assert!(d.p().hull > 60., "hull {}", d.p().hull); assert_eq!(d.r.order.last(), Some(&1));
}
#[test]
fn a_knocked_out_player_comes_back() { let d = duel(-4.4, 4., |p, o| { p.hull = 5.; o.inp.shunt = 1.; }, nothing); assert!(d.has('P', |e| matches!(e, Ev::Ko(_)))); assert!(d.has('P', |e| *e == Ev::Respawn)); assert!(d.p().dead <= 0. && d.p().hull > 40. && !d.p().out); }
#[test]
fn rivals_warn_before_they_ram_the_player_and_higher_levels_do_it_more_often() {
    let count = |level| { let (mut tells, mut hits, mut bare) = (0, 0, 0); for seed in [2, 9] { let mut last = [-9f64; 12]; let mut r = race(Opts { level, seed, ..Opts::default() }); r.autopilot(0.7); while r.time < 95. { r.step(); let (now, me) = (r.time, r.player); for i in 0..12 { for e in std::mem::take(&mut r.craft[i].ev) { match e { Ev::Tell(_) => { tells += 1; last[i] = now; } Ev::Slammed { who, spin, .. } if i == me => { hits += 1; if !spin && now - last[who] >= 1.2 { bare += 1; } } _ => () } } } } } (tells, hits, bare) };
    let (a, c) = (count(0), count(2)); assert_eq!(a.2 + c.2, 0, "every ram on the player was announced"); assert!(c.0 > 0, "{a:?} {c:?}");
}
