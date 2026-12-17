# Starter
    cargo test --manifest-path sim/Cargo.toml
    cargo run --manifest-path sim/Cargo.toml > web/public/run.json
    cd web && npm install && npm run build && python3 -m http.server 8000 -d public
Open http://localhost:8000
