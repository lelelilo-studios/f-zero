//! How a person fares with on/off keys, a reaction delay, an imperfect line and the game's own steering ramp and assist: the twin of tools/keybot.mjs
mod common;
use common::*;
use m3::js::{atan2, sin};
use m3::sign;
use sim::*;

/// the player's time, the best rival's, and how often the player fell
fn fly(o: Opts) -> (f64, f64, usize) {
    #[derive(Clone, Copy)] struct K { steer: f64, ab: f64, th: f64, br: bool, su: bool }
    let mut r = race(o); let (t, line, me) = (r.track.clone(), r.line.clone(), r.player); let (mut k, mut q) = (K { steer: 0., ab: 0., th: 1., br: false, su: false }, std::collections::VecDeque::new()); let (delay, skill, mut w, mut n, mut wait, mut falls) = (0.13, 0.8, 0., 0, 0., 0);
    while !(r.me().finished && r.craft.iter().enumerate().any(|(i, c)| i != me && c.finished)) && r.time < 330. {
        let (now, p) = (r.time, r.me()); if n % 4 == 0 {
            let v = f64::max(30., p.speed); let la = 14. + v * 0.42; let (x, z) = p.aim(&t, p.s + la, line.at(p.s + la) * 0.62); w = w * 0.6 + p.yaw_rate * 0.4; let e = atan2(x, z) - w * (delay + 0.05) * skill - sin(p.slip) * 0.35 * skill; let kk = t.frame(p.s + v * 0.55).k; let bend = kk.abs() * v;
            q.push_back((now, K { steer: if e > 0.035 { 1. } else if e < -0.035 { -1. } else { 0. }, ab: if bend > 0.72 && e * -sign(kk) > -0.03 { -sign(kk) } else { 0. }, th: if bend > 1.12 { 0. } else { 1. }, br: bend > 1.35, su: kk.abs() < 0.0015 && p.hull > 52. && now > 5. }));
        } n += 1; while q.front().is_some_and(|e| e.0 < now - delay) { k = q.pop_front().unwrap().1; }
        if !p.finished { let mut i = p.inp; i.steer = k.steer; i.thrust = if now < -1.1 { 0. } else { k.th }; i.brake = (k.br && p.grounded) as u8 as f64; i.ab_r = (k.ab > 0.) as u8 as f64; i.ab_l = (k.ab < 0.) as u8 as f64; i.pitch = (p.air_time > 0.1 && p.air_time < 0.5) as u8 as f64; if k.su && now > wait { i.surge = true; wait = now + 4.; } r.me_mut().inp = i; }
        r.step(); falls += r.me().ev.iter().filter(|e| **e == Ev::Fall).count(); for c in &mut r.craft { c.ev.clear(); }
    }
    (r.me().finish_time, r.craft.iter().enumerate().filter(|(i, _)| *i != me).map(|(_, c)| if c.finished { c.finish_time } else { 999. }).fold(1e9, f64::min), falls)
}
#[test]
fn every_craft_can_be_raced_by_keyboard_alone() { for ship in 0..4 { let (time, _, falls) = fly(Opts { level: 0, ship, laps: 1, seed: 3, ..Opts::default() }); assert!(time > 100. && time < 145., "{} {time}", SHIPS[ship].name); assert!(falls < 2); } }
/// rivals pace themselves against the player, so difficulty shows in how far ahead of the best of them the player gets, not in lap times
#[test]
fn difficulty_orders_sensibly() { let lead = [0, 1, 2].map(|level| [3, 5].map(|seed| { let (me, best, _) = fly(Opts { level, seed, laps: 2, ..Opts::default() }); (best - me) / 2. }).iter().sum::<f64>()); assert!(lead[0] > lead[1] - 0.6 && lead[1] > lead[2] - 0.6 && lead[0] > lead[2] + 1., "{lead:?}"); }
