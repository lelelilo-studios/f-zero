//! The circuits. Each world has its own rock, sky and light, and only one is ever loaded; which one, and how to get to another, is the shell's business.
#[derive(Clone, Copy, Debug)]
pub struct Circuit {
    pub id: &'static str, pub name: &'static str, pub dir: &'static str, pub planet: &'static str, pub line: &'static str, /** what a lap takes a good driver */ pub lap: &'static str, pub sights: [&'static str; 4], pub over: &'static str,
    /// the names its records and the ghost of its best lap are kept under
    pub records: &'static str, pub ghost: &'static str,
    /// no sea, no clouds to fly through, no space: a world of rock and dust
    pub dry: bool,
}
pub static CIRCUITS: [Circuit; 2] = [
    Circuit { id: "saltglass", name: "Saltglass Strait", dir: "assets/", planet: "Tidewater", line: "Under the sea in glass, out over the clouds, and back down in one long fall", lap: "1:50", sights: ["The Undertow", "The Halo", "Zenith", "The Fall"], over: "Saltglass Strait Grand Circuit", records: "records3", ghost: "ghost4", dry: false },
    Circuit { id: "redwake", name: "Redwake Rift", dir: "assets/ochra/", planet: "Ochra", line: "Down a dry sea’s canyons, through a storm, and round the outside of a pipe", lap: "1:27", sights: ["The Throat", "Leviathan", "Redwall", "Old Main"], over: "Redwake Rift Grand Circuit", records: "records3.redwake", ghost: "ghost4.redwake", dry: true },
];
/// which one goes by that name; the first if none does
pub fn find(id: &str) -> usize { CIRCUITS.iter().position(|c| c.id == id).unwrap_or(0) }
