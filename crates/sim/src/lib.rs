//! OVERTIDE without a picture: the road, the race that is run on it, the cameras that follow it, and the readers for what both are stored in.
//! Everything is f64 and written in the order the JavaScript version works in, with the engine's own sin, exp and the rest (m3::js), so that a seed gives the same race in both.
pub mod camera;
pub mod circuit;
pub mod inflate;
pub mod json;
pub mod mesh;
pub mod pilots;
pub mod race;
pub mod ships;
pub mod track;
pub use camera::{ChaseCam, CineCam, WreckView};
pub use circuit::{CIRCUITS, Circuit};
pub use json::J;
pub use pilots::PILOTS;
pub use race::{Craft, DT, Ev, Input, KMH, Line, Opts, Race, Snap, State, Vis};
pub use ships::{SCALE, SHIPS, Ship};
pub use track::{Frame, Track};
