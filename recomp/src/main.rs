//! dtr-recomp EXE DOSSIER [module] [préfixe] [version] [--runtime DOSSIER]
//!   ex. : dtr-recomp INTRO.EXE build/gen_intro intro I de
//! Mêmes arguments que `python -I tools/recomp.py`. version (fr, en, es, de) : choisit les listes
//! runtime/overrides_<module>_<version>.txt. --runtime : dossier runtime/ du dépôt (défaut : ./runtime).

use std::path::PathBuf;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut runtime = PathBuf::from("runtime");
    if let Some(p) = args.iter().position(|a| a == "--runtime") {
        if p + 1 < args.len() {
            runtime = PathBuf::from(args.remove(p + 1));
        }
        args.remove(p);
    }
    if args.len() < 2 {
        eprintln!("usage : dtr-recomp EXE DOSSIER [module] [préfixe] [version] [--runtime DOSSIER]");
        std::process::exit(2);
    }
    let get = |k: usize, def: &'static str| args.get(k).map(String::as_str).unwrap_or(def).to_string();
    let (module, prefix, version) = (get(2, "tucker"), get(3, "F"), get(4, "fr"));
    let res = dtr_recomp::Recompiler::new(args[0].as_ref())
        .and_then(|mut r| r.run(&runtime, args[1].as_ref(), &module, &prefix, &version));
    match res {
        Ok(summary) => println!("{summary}"),
        Err(e) => {
            eprintln!("erreur : {e}");
            std::process::exit(1);
        }
    }
}
