use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    println!("VPM - Vryon package manager ");

    if args.len() == 1 {
        println!("welcome to VRYON");
    }
}