//! Traducteur de DoubleTroubleRecomp (portage Rust de tools/recomp.py et tools/le.py), sans Python ni capstone à
//! installer : capstone 5.0.6 est compilé dans l'exécutable. Utilisé par `dtr-recomp` et, à terme, par le launcher.
//! Le C produit dérive du TUCKER.EXE de l'utilisateur : il reste dans build/ et n'est pas distribué.

pub mod le;
pub mod recomp;
pub mod version;

pub use recomp::Recompiler;
