//! Four craft, one physics model. Ratings steer real numbers in race.rs.
/// the hulls are modelled large and raced at this scale: about a tenth of the road's width
pub const SCALE: f64 = 0.64;
#[derive(Clone, Copy, Debug)]
pub struct Ship {
    pub id: &'static str, pub half: f64, pub seat: [f64; 3], pub rim: f64, pub noz: &'static [[f64; 4]], pub tips: [f64; 3], pub intake: [f64; 3], pub num_t: [f64; 4], pub num_s: [f64; 4],
    pub name: &'static str, pub maker: &'static str, pub number: u32, pub hull: f64, pub top: f64, pub accel: f64, pub grip: f64, pub turn: f64, pub surge: f64, pub mass: f64, pub blurb: &'static str,
}
pub static SHIPS: [Ship; 4] = [
    Ship { id: "kestrel", half: 2.17, seat: [0., 1.57, -0.5], rim: 1.138, noz: &[[0., 0.56, 3.84, 0.31], [1.68, 0.56, 3.78, 0.20], [-1.68, 0.56, 3.78, 0.20]], tips: [2.12, 1.52, 3.55], intake: [1.56, 0.455, -2.6], num_t: [0., -2.62, 0.46, 0.62], num_s: [2.55, 0.56, 0.62, 0.40],
        name: "Kestrel", maker: "Halden Aero", number: 7, hull: 100., top: 1.000, accel: 1.00, grip: 1.00, turn: 1.00, surge: 1.00, mass: 1.00, blurb: "Balanced and honest. Forgives a late airbrake." },
    Ship { id: "mantis", half: 2.62, seat: [0., 1.6, -0.62], rim: 1.164, noz: &[[0., 0.56, 2.98, 0.28], [1.53, 0.58, 3.33, 0.215], [-1.53, 0.58, 3.33, 0.215]], tips: [2.62, 0.98, 0.2], intake: [1.2, 0.33, -4.2], num_t: [0., 1.62, 0.40, 0.52], num_s: [1.75, 0.60, 0.60, 0.38],
        name: "Mantis", maker: "Orrery Works", number: 23, hull: 78., top: 0.992, accel: 1.16, grip: 1.12, turn: 1.10, surge: 1.10, mass: 0.82, blurb: "Light, twitchy, fastest out of the hairpin. Hates walls." },
    Ship { id: "ironwood", half: 2.46, seat: [0., 1.73, -0.22], rim: 1.297, noz: &[[0.38, 0.60, 3.70, 0.275], [-0.38, 0.60, 3.70, 0.275], [1.86, 0.62, 3.98, 0.26], [-1.86, 0.62, 3.98, 0.26]], tips: [2.18, 1.6, 3.7], intake: [1.86, 0.56, -2.2], num_t: [0., -2.35, 0.78, 1.02], num_s: [2.65, 0.66, 0.72, 0.46],
        name: "Ironwood", maker: "Brandt & Sons", number: 41, hull: 136., top: 1.012, accel: 0.86, grip: 0.90, turn: 0.93, surge: 0.90, mass: 1.38, blurb: "A freight train. Wins every argument at the door." },
    Ship { id: "sable", half: 2.52, seat: [0., 1.5, -0.58], rim: 1.066, noz: &[[0., 0.56, 3.29, 0.30], [0.98, 0.64, 3.70, 0.19], [-0.98, 0.64, 3.70, 0.19]], tips: [2.54, 1.02, 3.2], intake: [0.98, 0.74, -1.0], num_t: [0., -2.70, 0.34, 0.52], num_s: [2.0, 0.70, 0.56, 0.30],
        name: "Sable", maker: "Nocturne", number: 88, hull: 88., top: 1.022, accel: 0.94, grip: 0.86, turn: 1.02, surge: 1.16, mass: 0.95, blurb: "Slides everywhere. Built around the slip-kick." },
];
pub fn ship(id: &str) -> Option<usize> { SHIPS.iter().position(|s| s.id == id) }
