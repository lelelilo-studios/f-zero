//! The Rust sim against the JavaScript one: see tools/trace.mjs. They agree to the last bit, so hashes are enough; when one no longer matches, whole traces show where they part.
mod common;
use common::*;
use sim::J;

fn golden() -> &'static J { static G: std::sync::OnceLock<J> = std::sync::OnceLock::new(); G.get_or_init(|| J::read(include_bytes!("golden.json")).unwrap()) }
#[test]
fn races_and_cameras_are_the_js_ones() {
    // two at a time: a race takes a second or so, more without optimisation
    let runs = golden()["runs"].arr(); let next = std::sync::atomic::AtomicUsize::new(0); let bad = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..2 { s.spawn(|| while let Some(o) = runs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let (mut want, mut x, mut done, mut n) = (o["hash"].str().split(' '), HASH, 0, 0); let mut first = None; play(o, &mut |a| { x = hash(&a[done..], x); done = a.len(); n += 5; if want.next() != Some(&format!("{x:x}")) && first.is_none() { first = Some(n); } });
        if let Some(n) = first { bad.lock().unwrap().push(format!("{} differs from some time in the 5 s before {n} s", o["name"].str())); }
    }); }); let bad = bad.into_inner().unwrap(); assert!(bad.is_empty(), "{bad:#?}\nnode tools/trace.mjs DIR; SIM_TRACES=DIR cargo test --release -p sim --test parity -- --nocapture");
}
#[test]
fn the_maths_is_v8s() {
    use m3::js::*; for q in golden()["maths"].arr() {
        let mut r = m3::Mulberry::new(31); let a: Vec<f64> = (0..20000).map(|i| { let x = (r.next() - 0.5) * [2., 20., 1300., 1e-3, 1e-9][i % 5]; let y = (r.next() - 0.5) * [40., 0.02][i % 2]; let u = (r.next() - 0.5) * 2.;
            match q[0].str() { "sin" => sin(x), "cos" => cos(x), "tan" => tan(x), "exp" => exp(x), "atan" => atan(x), "atan2" => atan2(y, x), "asin" => asin(u), "acos" => acos(u), "pow" => pow(y.abs() + 1e-3, u * 6.), "hypot" => hypot3(x, y, u), "round" => round(x), k => panic!("{k}") } }).collect(); assert_eq!(format!("{:x}", hash(&a, HASH)), q[1].str(), "{}", q[0].str());
    }
}
#[test]
fn the_road_is_the_js_one() { for q in golden()["places"].arr() { assert_eq!(format!("{:x}", hash(&places(q[0].str(), q[1].u()), HASH)), q[2].str(), "{}", q[0].str()); } for q in golden()["lines"].arr() { assert_eq!(format!("{:x}", hash(&line(q[0].str()), HASH)), q[1].str(), "{}", q[0].str()); } }
#[test]
fn meshes_unpack_as_in_js() { for m in golden()["meshes"].arr() { mesh(m).unwrap_or_else(|e| panic!("{m}: {e}")); } }

/// with whole traces to hand: how far apart, and from where on
#[test]
fn whole_traces() {
    let Ok(dir) = std::env::var("SIM_TRACES") else { return }; let read = |f: String| -> Vec<f64> { std::fs::read(format!("{dir}/{f}")).map(|b| b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()).unwrap_or_default() }; let mut bad = 0;
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|f| f.file_name().to_string_lossy().into_owned()).collect(); names.sort();
    for f in names { let (name, kind) = f.rsplit_once('.').unwrap(); let want = read(f.clone()); let (got, at, note) = match kind {
        "run" => { let o = J::read(&std::fs::read(format!("{dir}/{name}.json")).unwrap()).unwrap(); let t = std::time::Instant::now(); let r = play(&o, &mut |_| ()); let took = t.elapsed(); let mut ev = [0; EVENTS.len()]; for &i in &r.at { if r.out[i] == 1. { ev[r.out[i + 3] as usize] += 1; } }
            let me = r.race.me(); let note = format!("{:.2} s, {} records; player {} in {:.3} s, knocked out {}; {}", took.as_secs_f64(), r.at.len(), me.place, me.finish_time, r.race.craft.iter().filter(|c| c.out).count(), EVENTS.iter().zip(ev).filter(|e| e.1 > 0).map(|(e, n)| format!("{e} {n}")).collect::<Vec<_>>().join(", ")); (r.out, r.at, note) }
        "places" => { let g = places(name, 8000); let at = (0..g.len()).step_by(g.len() / 8000).collect(); (g, at, String::new()) } "line" => (line(name), vec![0], String::new()), _ => continue };
        let first = got.iter().zip(&want).position(|(a, b)| a != b); let far = got.iter().zip(&want).map(|(a, b)| (a - b).abs()).fold(0., f64::max); println!("{f}: {} numbers, {}{}{note}", want.len(), if first.is_none() && got.len() == want.len() { "all equal" } else { "DIFFERENT" }, if note.is_empty() { "" } else { "; " });
        if first.is_some() || got.len() != want.len() { bad += 1; let i = first.unwrap_or(0); let r = at[at.partition_point(|&a| a <= i) - 1]; println!("  {} here, {} there; first at {i}, number {} of the record {:?}: {:e} here, {:e} there; at most {far:e} apart", got.len(), want.len(), i - r, &got[r..(r + 5).min(got.len())], got[i], want[i]); }
    }
    if let Ok(b) = std::fs::read(format!("{dir}/meshes.json")) { let t = std::time::Instant::now(); let m = J::read(&b).unwrap(); let e: Vec<_> = m.arr().iter().filter_map(|m| mesh(m).err().map(|e| format!("{m}: {e}"))).collect(); println!("meshes: {} read, {} differ {:?}, {:.2} s with reading the files", m.arr().len(), e.len(), e.first(), t.elapsed().as_secs_f64()); bad += e.len(); }
    assert_eq!(bad, 0);
}
