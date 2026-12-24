//! The twelve who race: cushions from the Lelelilo workshop, each cut from its own cloth. They change nothing in the handling; pick whoever you like.
#[derive(Clone, Copy, Debug)]
pub struct Who { pub id: &'static str, pub name: &'static str, pub cloth: &'static str, pub line: &'static str, /** the craft that is theirs */ pub ship: Option<&'static str>, pub tint: &'static str }
const fn who(id: &'static str, name: &'static str, cloth: &'static str, line: &'static str, ship: Option<&'static str>, tint: &'static str) -> Who { Who { id, name, cloth, line, ship, tint } }
pub static PILOTS: [Who; 12] = [
    who("lumina", "Lumina", "Glowing gold felt", "Lit from the inside. Leads by example, brakes by accident.", Some("kestrel"), "#ffb52e"),
    who("nori", "Nori", "Grey felt, quilted jacket", "Hears a rival coming two corners away.", None, "#9fb6d6"),
    who("pip", "Pip", "Cream chunky knit", "Wears the hard hat because of last season.", None, "#f3c77a"),
    who("tansy", "Tansy", "Mustard knit, hi-vis vest", "Has tested every guard rail on the Strait. Twice.", None, "#d6e83a"),
    who("mochi", "Mochi", "Rose velvet", "Half asleep until the lights go out.", None, "#f3a3b8"),
    who("wren", "Wren", "Brushed flannel check", "Shy on the grid. Not shy at the apex.", None, "#4fae86"),
    who("biscuit", "Biscuit", "Patched burlap", "Runs on crumbs and stubbornness.", None, "#f08a24"),
    who("juno", "Juno", "Sand felt, green leather", "Never seen without the shades, even in the tunnel.", Some("mantis"), "#39b39c"),
    who("quill", "Quill", "Sky-blue felt", "Worked the racing line out on paper first.", None, "#8fc0ee"),
    who("sorrel", "Sorrel", "Sage burlap, straw hat", "Stops for flowers. Only for flowers.", None, "#9ccb86"),
    who("moss", "Moss", "Fern corduroy", "Flew mail over these islands before there was a track.", Some("ironwood"), "#7fae72"),
    who("marlow", "Marlow", "Old racing sail", "Sewn on this very quay from a sail that never lost.", Some("sable"), "#ff7a3a"),
];
/// whoever that craft belongs to
pub fn pilot_for(ship: &str) -> usize { PILOTS.iter().position(|p| p.ship == Some(ship)).unwrap_or(0) }
