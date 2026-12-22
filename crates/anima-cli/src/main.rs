use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => println!("anima {}", anima_core::VERSION),
        Some("--help") | Some("-h") | None => {
            println!("anima {} — ANIMA Studio", anima_core::VERSION);
            println!("usage : anima <journal|ref|wake|pull|fait|acteurs|lint|index|sessions|export|bench>");
        }
        Some(cmd) => {
            eprintln!("anima : commande inconnue « {cmd} » (voir anima --help)");
            std::process::exit(2);
        }
    }
}
