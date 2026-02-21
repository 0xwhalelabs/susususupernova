use std::env;

fn arg_flag(name: &str, default: &str) -> String {
    let args: Vec<String> = env::args().collect();
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| default.to_string())
}

fn main() {
    let mode = arg_flag("--mode", "paper");
    let once = env::args().any(|a| a == "--once");

    println!(
        "{{\"service\":\"arb_engine\",\"mode\":\"{}\",\"once\":{},\"status\":\"started\",\"note\":\"scaffold binary; wire feeds/quotes/execution next\"}}",
        mode, once
    );
}
