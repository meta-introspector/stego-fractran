# Stego-FRACTRAN

Steganographic FRACTRAN: Conway's PRIMEGAME hidden in plain sight.

## Play

**[▶ Star Navigator](https://meta-introspector.github.io/stego-fractran/)** — fly a ship, collect stars, secretly compute primes.

The game runs PRIMEGAME on every frame. Collecting a star advances 10 extra steps.
Press `Ctrl+E` to export an NFT payload with hidden prime discoveries.

## Homomorphic Mode (Rust)

Run PRIMEGAME on **encrypted integers** via tfhe-rs — the server never sees the values.

```sh
nix develop --command cargo run --release -- 3 achievement
# Outputs: achievement.json (gamestate) + achievement.svg (stego screenshot)
```

Verified trace: `2 → 15 → 825 → 725 → 1925` matches plaintext exactly.
~63s per FHE step on CPU.

## Architecture

| Layer | What | Where |
|-------|------|-------|
| Game | Star Navigator HTML5 | `docs/index.html` |
| Stego | Zero-width chars in SVG | achievement export |
| FHE | tfhe-rs FheUint64 | `src/main.rs` |
| Sharing | Serialized gamestate JSON | pastebin / IPFS |
