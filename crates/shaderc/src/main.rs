//! shaderc pack <shaders> <out dir> <frame.rs> [<dir for loose modules>]: the packs the game loads
//! shaderc corpus <frame.glsl> <dir>: every pair name.vert/name.frag there, translated and checked
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "pack" { pack(&a) } else { corpus() }
}
fn pack(a: &[String]) {
    let dir = Path::new(&a[2]);
    let frame = shaderc::frame_of(&std::fs::read_to_string(dir.join("frame.glsl")).unwrap()).unwrap();
    let rs = shaderc::pack::frame_rs(&frame);
    if std::fs::read_to_string(&a[4]).ok().as_deref() != Some(&rs) {
        std::fs::write(&a[4], rs).unwrap();
    }
    let mut bad = false;
    for (name, dry) in [("saltglass", false), ("redwake", true)] {
        match shaderc::pack::build(dir, &frame, dry) {
            Ok(b) => {
                let z = miniz_oxide::deflate::compress_to_vec_zlib(b.text.as_bytes(), 9);
                println!("{name}: {} programs, {} KB of WGSL, {} KB once each, {} KB packed", b.programs, b.raw >> 10, b.text.len() >> 10, z.len() >> 10);
                std::fs::create_dir_all(&a[3]).unwrap();
                let mut o = (b.text.len() as u32).to_le_bytes().to_vec(); o.extend(&z); std::fs::write(Path::new(&a[3]).join(format!("{name}.shaders")), o).unwrap();
                if let Some(d) = a.get(5) {
                    let d = Path::new(d).join(name);
                    std::fs::create_dir_all(&d).unwrap();
                    for (n, s) in &b.modules {
                        std::fs::write(d.join(format!("{n}.wgsl")), s).unwrap();
                    }
                }
            }
            Err(e) => { bad = true; println!("{name}:\n{e}") }
        }
    }
    std::process::exit(bad as i32);
}
fn corpus() {
    let a: Vec<String> = std::env::args().collect();
    let (frame, dir) = (shaderc::frame_of(&std::fs::read_to_string(&a[2]).unwrap()).unwrap(), Path::new(&a[3]));
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().filter_map(|f| f.unwrap().file_name().to_str().unwrap().strip_suffix(".vert").map(String::from)).collect();
    names.sort();
    let (mut ok, mut bad, mut bytes) = (0, 0, 0);
    for n in names {
        let r = |e: &str| std::fs::read_to_string(dir.join(format!("{n}.{e}"))).unwrap();
        let p = match shaderc::compile(&frame, &r("vert"), &r("frag"), &["tD"]) {
            Ok(p) => p,
            Err(e) => {
                bad += 1;
                println!("{n}: {}", e.chars().take(300).collect::<String>());
                continue;
            }
        };
        let mut good = true;
        for (k, s) in [("vs", &p.vs), ("fs", &p.fs)] {
            std::fs::write(dir.join(format!("{n}.{k}.wgsl")), s).unwrap();
            bytes += s.len();
            if let Err(e) = shaderc::check(s) {
                good = false;
                println!("{n}.{k}: {}", e.lines().take(12).collect::<Vec<_>>().join("\n"));
            }
        }
        if good { ok += 1 } else { bad += 1 }
    }
    println!("{ok} fine, {bad} not, {bytes} bytes");
}
