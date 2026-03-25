use tfhe::prelude::*;
use tfhe::{generate_keys, set_server_key, ConfigBuilder, FheUint64, ClientKey, ServerKey};
use std::time::Instant;

const PRIMEGAME: [(u64, u64); 14] = [
    (17, 91), (78, 85), (19, 51), (23, 38), (29, 33),
    (77, 29), (95, 23), (77, 19), (1, 17), (11, 13),
    (13, 11), (15, 14), (15, 2), (55, 1),
];

fn fhe_step(state: &FheUint64) -> FheUint64 {
    let mut result = state.clone();
    let mut done = FheUint64::encrypt_trivial(0u64);
    for &(n, d) in &PRIMEGAME {
        let remainder = &result % d;
        let divisible = remainder.eq(0u64);
        let not_done = done.eq(0u64);
        let should_apply = &divisible & &not_done;
        let new_val = (&result * n) / d;
        result = should_apply.if_then_else(&new_val, &result);
        done = should_apply.if_then_else(&FheUint64::encrypt_trivial(1u64), &done);
    }
    result
}

/// Gamestate: serializable checkpoint for sharing via pastebin
#[derive(serde::Serialize, serde::Deserialize)]
struct GameState {
    step: usize,
    plaintext_trace: Vec<u64>,
    encrypted_state: Vec<u8>,
    server_key: Vec<u8>,
    timestamp: u64,
}

/// Achievement screenshot with stego data hidden in SVG
fn render_achievement_svg(step: usize, trace: &[u64], stego_payload: &str) -> String {
    let last = trace.last().copied().unwrap_or(0);
    let primes_found: Vec<u64> = trace.iter()
        .filter(|&&v| v > 1 && (v & (v - 1)) == 0)
        .map(|v| 63 - v.leading_zeros() as u64)
        .collect();
    // Stego: hide payload in zero-width characters inside a text element
    let zwc: String = stego_payload.bytes()
        .flat_map(|b| {
            let hi = (b >> 4) & 0xf;
            let lo = b & 0xf;
            // Map nibbles to zero-width chars U+200B..U+200F, U+2060..U+206A
            [char::from_u32(0x200B + hi as u32).unwrap(),
             char::from_u32(0x200B + lo as u32).unwrap()]
        })
        .collect();

    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="400">
  <rect width="600" height="400" fill="#0a0a2e"/>
  <text x="300" y="50" text-anchor="middle" fill="#0ff" font-size="24" font-family="monospace">🏆 STEGO-FRACTRAN ACHIEVEMENT</text>
  <text x="300" y="100" text-anchor="middle" fill="#0f0" font-size="18" font-family="monospace">Step {step} · State {last}</text>
  <text x="300" y="140" text-anchor="middle" fill="#ff0" font-size="16" font-family="monospace">Primes found: {primes}</text>
  <text x="300" y="180" text-anchor="middle" fill="#888" font-size="12" font-family="monospace">PRIMEGAME on encrypted integers (tfhe-rs)</text>
  {stars}
  <text x="0" y="0" fill="none" font-size="0">{zwc}</text>
</svg>"##,
        step = step,
        last = last,
        primes = if primes_found.is_empty() { "searching...".into() } else { format!("{:?}", primes_found) },
        stars = trace.iter().enumerate().take(20).map(|(i, v)| {
            let x = 50 + (i % 10) * 55;
            let y = 220 + (i / 10) * 60;
            let is_pow2 = *v > 1 && (*v & (*v - 1)) == 0;
            let fill = if is_pow2 { "#ff0" } else { "#444" };
            format!(r##"<circle cx="{x}" cy="{y}" r="8" fill="{fill}"/><text x="{x}" y="{ty}" text-anchor="middle" fill="#aaa" font-size="9" font-family="monospace">{v}</text>"##,
                x=x, y=y, ty=y+22, fill=fill, v=v)
        }).collect::<Vec<_>>().join("\n  "),
        zwc = zwc,
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let max_steps: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(3);
    let save_path = args.get(2).map(|s| s.as_str());

    eprintln!("=== Stego-FRACTRAN: Homomorphic PRIMEGAME ===");
    eprintln!("Generating FHE keys...");
    let t0 = Instant::now();

    let config = ConfigBuilder::default().build();
    let (ck, sk) = generate_keys(config);
    set_server_key(sk.clone());
    eprintln!("Keys ready ({:.1}s)\n", t0.elapsed().as_secs_f64());

    let mut state = FheUint64::encrypt(2u64, &ck);
    let mut trace: Vec<u64> = vec![2];

    for i in 0..max_steps {
        let t1 = Instant::now();
        state = fhe_step(&state);
        let plain: u64 = state.decrypt(&ck);
        trace.push(plain);
        let is_pow2 = plain > 1 && (plain & (plain - 1)) == 0;
        let tag = if is_pow2 { format!(" ★ prime {}!", 63 - plain.leading_zeros()) } else { String::new() };
        eprintln!("  Step {} → {} ({:.1}s){}", i, plain, t1.elapsed().as_secs_f64(), tag);
    }

    // Serialize encrypted state for sharing
    let enc_bytes = bincode::serialize(&state).unwrap_or_default();
    let sk_bytes = bincode::serialize(&sk).unwrap_or_default();

    let gamestate = GameState {
        step: max_steps,
        plaintext_trace: trace.clone(),
        encrypted_state: enc_bytes,
        server_key: sk_bytes,
        timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
    };

    // Output gamestate JSON to stdout (for piping to pastebin)
    let gs_json = serde_json::to_string(&gamestate).unwrap();

    // Render achievement SVG with stego payload
    let stego_data = serde_json::to_string(&trace).unwrap();
    let svg = render_achievement_svg(max_steps, &trace, &stego_data);

    if let Some(path) = save_path {
        std::fs::write(format!("{}.json", path), &gs_json).unwrap();
        std::fs::write(format!("{}.svg", path), &svg).unwrap();
        eprintln!("\nSaved: {}.json (gamestate) + {}.svg (achievement)", path, path);
    } else {
        println!("{}", gs_json);
        eprintln!("\nPipe to pastebin: stego-fractran 3 | curl -X POST -d @- http://localhost:8107/api/paste");
    }
}
