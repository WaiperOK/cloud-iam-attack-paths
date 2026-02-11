use std::env;

use cloud_iam_attack_paths::evaluate;

fn main() {
    let args: Vec<String> = env::args().collect();
    let text = if args.len() > 1 { &args[1] } else { "internal note" };
    let out = evaluate(text);
    println!("level={} score={:.3}", out.level, out.score);
}
