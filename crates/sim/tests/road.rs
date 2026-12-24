//! The JS version's tests of the road and of how a craft holds it: road, setpieces, keys and the track's part of game.test.mjs
mod common;
use common::*;
use m3::js::{acos, sin};
use sim::race::PAD;
use sim::*;

/// put a lone craft on the road at (s,u) doing v, drive it with steer(t), and report everything that went wrong before `to`
struct Drive { air: usize, bad: usize, lo: f64, hi: f64, tilt: f64, r: Race }
fn alone(s: f64, u: f64, v: f64, ship: usize, assist: f64) -> Race { let mut r = race(Opts { solo: true, ship, assist, ..Opts::default() }); r.time = 1.; r.state = State::Race; let t = track(); let p = r.me_mut(); p.reset(t, t.wrap(s), u); p.vel = p.fwd * v; p.lap = 1; r }
fn drive(s: f64, u: f64, v: f64, to: f64, steer: &dyn Fn(f64) -> f64, ship: usize, assist: f64, surge: bool) -> Drive {
    let mut d = Drive { air: 0, bad: 0, lo: 9., hi: 0., tilt: 0., r: alone(s, u, v, ship, assist) }; let (t, mut now) = (track(), 0.);
    while t.delta(d.r.me().s, to) < 0. && now < 16. {
        let i = &mut d.r.me_mut().inp; i.thrust = 1.; i.steer = steer(now); if surge && now > 0.3 && now < 0.4 { i.surge = true; } d.r.step(); now += DT; let p = d.r.me_mut();
        d.air += !p.grounded as usize; d.lo = d.lo.min(p.h); d.hi = d.hi.max(p.h); d.tilt = d.tilt.max(acos(t.ride(p.s, p.u).u.dot(p.up).min(1.))); d.bad += p.ev.drain(..).filter(|e| *e == Ev::Fall).count(); if p.dead > 0. { break; }
    } d
}
fn hands_off(_: f64) -> f64 { 0. }

#[test]
fn track_is_a_closed_loop_with_unit_frames_everywhere() {
    for name in ["saltglass", "redwake"] {
        let t = &place(name).track; let (a, b) = (t.frame(0.), t.frame(t.length - 0.01)); assert!(a.p.dist(b.p) < 0.1);
        let mut s = 0.; while s < t.length { let f = t.frame(s); for v in [f.t, f.r, f.u] { assert!((v.len() - 1.).abs() < 2e-3, "s={s}"); } assert!(f.t.dot(f.u).abs() < 5e-3, "s={s}"); assert!(f.hw > 10. || name == "redwake", "s={s}"); s += 7.; }
    }
}
#[test]
fn project_inverts_surface() { for name in ["saltglass", "redwake"] { let t = &place(name).track; let mut s = 5.; while s < t.length { for u in [-9., 0., 9.] { if t.in_gap(s) { continue; } let q = t.project(t.surface(s, u).p, s + 4.); assert!((q.s - s).abs() < 0.5 && (q.u - u).abs() < 0.5, "{name} s={s} u={u} -> {q:?}"); } s += 211.; } } }
#[test]
fn a_craft_stays_on_the_corkscrew_in_any_lane_at_any_speed_whatever_the_driver_does() {
    let [a, b] = track().corkscrew; let hands: [&dyn Fn(f64) -> f64; 5] = [&hands_off, &|t| sin(t * 2.4), &|t| -sin(t * 5.), &|_| 1., &|_| -1.];
    for ship in 0..4 { for u in [-13., -7., 0., 7., 13.] { for v in [60., 168., 235.] { for (k, st) in hands.iter().enumerate() { for assist in [0., 0.55] {
        let d = drive(a - 60., u, v, b + 60., st, ship, assist, k & 1 == 1); assert!(d.air == 0 && d.bad == 0 && d.lo > 0.3 && d.hi < 1.5 && d.tilt < 0.01, "ship {ship} u {u} v {v} hands {k} assist {assist}: air {} bad {} h {}..{} tilt {}", d.air, d.bad, d.lo, d.hi, d.tilt);
    } } } } }
}
#[test]
fn hands_off_in_the_corkscrew_holds_the_lane() { let [a, b] = track().corkscrew; for u in [-12., -5., 5., 12.] { let d = drive(a, u, 168., b, &hands_off, 0, 0.55, false); assert!((d.r.me().u - u).abs() < 1.5, "{u} -> {}", d.r.me().u); } }
#[test]
fn nothing_but_the_leap_throws_a_craft_off_the_road() { let t = track(); let mut s = 0.; while s < t.length { for u in [-11., 0., 11.] { let g = t.delta(t.gap[0], s); if g > -190. && g < 330. { continue; } let d = drive(s, u, 235., s + 280., &hands_off, 0, 0.55, false); assert_eq!(d.air + d.bad, 0, "s={s} u={u}"); } s += 173.; } }
#[test]
fn steering_builds_along_an_s_curve_in_about_a_quarter_of_a_second_and_never_overshoots() {
    let mut r = alone(track().loop_[1] + 663., 0., 0., 0, 0.); let (mut t90, mut first, mut big, mut last, mut max) = (0., 0., 0f64, 0., 0f64);
    for i in 0..120 { r.me_mut().inp.steer = 1.; r.step(); let st = r.me().steer; let d = st - last; last = st; if i == 0 { first = d; } big = big.max(d); max = max.max(st); if t90 == 0. && st > 0.9 { t90 = i as f64 * DT; } }
    assert!(t90 > 0.1 && t90 < 0.3, "t90 {t90}"); assert!(max <= 1.0001); assert!(first < big * 0.45, "eases in");
}
#[test]
fn boosts_are_a_shove_never_a_step() {
    for ship in [0, 3] {
        let mut r = race(Opts { solo: true, ship, seed: 2, ..Opts::default() }); r.autopilot(0.96); let (mut v, mut top, mut at, mut boosts) = (0., 0., 0., 0);
        while r.time < 45. { r.step(); let time = r.time; let p = r.me_mut(); if p.ev.drain(..).any(|e| matches!(e, Ev::Pad(_) | Ev::Surge(_) | Ev::Slipkick(_) | Ev::Clean)) { boosts += 1; } let along = p.vel.dot(p.fwd); if time > 0.5 && p.grounded && p.hit < 0.01 && p.air_time == 0. { let d = (along - v).abs(); if v != 0. && d > top { top = d; at = p.s; } } v = if p.grounded { along } else { 0. }; }
        assert!(boosts > 4, "saw boosts: {boosts}"); assert!(top < 6., "ship {ship}: {top:.1} m/s in one tick at s={at:.0}");
    }
}
#[test]
fn a_craft_stays_on_the_loop_in_any_lane_at_any_speed_whatever_the_driver_does() {
    let [a, b] = track().loop_; let hands: [&dyn Fn(f64) -> f64; 3] = [&hands_off, &|t| sin(t * 2.4), &|t| m3::sign(sin(t * 7.)) * 0.6];
    for u in [-12., 0., 12.] { for v in [50., 120., 235.] { for st in hands { let d = drive(a - 60., u, v, b + 40., st, 0, 0.55, false); assert!(d.air == 0 && d.bad == 0 && d.lo > 0.3 && d.hi < 1.5 && d.tilt < 0.02, "u {u} v {v}: air {} bad {} h {}..{} tilt {}", d.air, d.bad, d.lo, d.hi, d.tilt); } } }
}
/// once round the tube, in metres
fn round_tube() -> f64 { let q = track().tube; 2. * track().frame((q[1] + q[2]) / 2.).hw }
#[test]
fn the_tube_can_be_driven_all_the_way_round() {
    let (t, w) = (track(), round_tube()); let [_, w1, w2, _] = t.tube;
    for dir in [-1., 1.] { for v in [120., 200.] {
        let mut r = alone(w1 + 20., 0., v, 0, 0.55); let (mut turned, mut u) = (0., 0.);
        while r.me().s < w2 - 20. && r.time < 12. { let i = &mut r.me_mut().inp; i.thrust = 1.; i.steer = dir; r.step(); let p = r.me(); turned += t.across(p.u, u, p.s); u = p.u; assert!(p.grounded && p.dead <= 0. && p.h > 0.3 && p.h < 1.5, "v={v} s={:.0} h={}", p.s, p.h); assert!(p.u.abs() <= w / 2. + 0.01); }
        assert!(turned * dir > w, "v={v} dir={dir}: went {:.2} times round", turned / w);
    } }
}
#[test]
fn coming_out_of_the_tube_upside_down_still_ends_on_the_road_unhurt() {
    let (t, w) = (track(), round_tube()); let [_, _, w2, w3] = t.tube; for u in [-w / 2. + 1., -26., 26., w / 2. - 1.] { for v in [120., 230.] { let d = drive(w2 - 160., u, v, w3 + 60., &hands_off, 0, 0.55, false); let p = d.r.me(); assert!(d.air == 0 && d.bad == 0, "u={u:.0} v={v}"); assert!(p.hull > 90., "hull {}", p.hull); assert!(p.u.abs() < t.frame(p.s).hw); } }
}
#[test]
fn every_pad_throws_the_craft_forward_and_says_which_pad_it_was() {
    let t = track(); for (i, &[s, u]) in t.pads.iter().enumerate() {
        let mut r = alone(s - 30., u, 165., 0, 0.); let (mut hit, mut v1) = (None, 0f64); for _ in 0..90 { r.me_mut().inp.thrust = 1.; r.step(); let p = r.me_mut(); for e in p.ev.drain(..) { if let Ev::Pad(k) = e { hit = Some(k); } } v1 = v1.max(p.speed); }
        assert!(hit.is_some_and(|h| h == i || (t.pads[h][0] - s).abs() < PAD[0] * 3.), "pad {i} at {s:.0}: {hit:?}"); assert!(v1 > 195., "pad {i}: {v1:.0} m/s");
    }
}
#[test]
fn every_charging_strip_mends_the_hull_and_says_so() {
    for &[a, b, u0, u1] in &track().charge {
        let mut r = alone(a - 4., (u0 + u1) / 2., 150., 0, 0.55); r.autopilot(0.96); r.me_mut().hull = 30.; let mut seen = vec![]; while r.me().s < b + 20. && r.time < 6. { r.step(); seen.extend(r.me_mut().ev.drain(..).filter_map(|e| if let Ev::Strip(on) = e { Some(on) } else { None })); }
        assert!(r.me().hull > 50., "strip at {a:.0}: {:.0}", r.me().hull); assert_eq!(seen.first(), Some(&true)); assert_eq!(seen.last(), Some(&false));
    }
}
