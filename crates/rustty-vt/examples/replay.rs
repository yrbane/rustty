//! Rejoue des flux d'octets capturés (`script`, pty…) dans un `Term` hors
//! écran et affiche l'écran obtenu, ligne par ligne, puis le curseur.
//!
//! `cargo run -p rustty-vt --example replay -- [--chunk N] <cols>x<rows> <fichier> [<cols>x<rows> <fichier>…]`
//!
//! Chaque paire taille/fichier redimensionne le terminal puis rejoue le
//! fichier ; `--chunk N` découpe l'entrée en morceaux de N octets.

use std::{env, fs};

use rustty_vt::Term;

fn size(spec: &str) -> (usize, usize) {
    let (c, r) = spec
        .split_once('x')
        .expect("taille attendue : <cols>x<rows>");
    (c.parse().expect("cols"), r.parse().expect("rows"))
}

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mut chunk = usize::MAX;
    if args.first().is_some_and(|a| a == "--chunk") {
        chunk = args[1].parse().expect("taille de morceau");
        args.drain(..2);
    }
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        eprintln!("usage : replay [--chunk N] <cols>x<rows> <fichier> [<cols>x<rows> <fichier>…]");
        std::process::exit(2);
    }
    let (cols, rows) = size(&args[0]);
    let mut term = Term::new(cols, rows, 1000);
    for pair in args.chunks(2) {
        let (cols, rows) = size(&pair[0]);
        term.resize(cols, rows);
        let bytes = fs::read(&pair[1]).expect("lecture du fichier");
        for piece in bytes.chunks(chunk.max(1)) {
            term.input(piece);
        }
    }
    for (i, line) in term.text().iter().enumerate() {
        println!("{i:2}|{}|", line.trim_end());
    }
    let cursor = term.cursor();
    println!("cursor {} {}", cursor.col, cursor.row);
}
