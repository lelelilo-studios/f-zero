//! shaderc corpus <frame.glsl> <dir>: every pair name.vert/name.frag there, translated and checked
use std::path::Path;
fn main() {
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
