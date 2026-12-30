export PATH := home_directory() / ".cargo/bin:" + env("PATH")

dev *args:
    cargo build -p mocha
    target/debug/mocha {{args}}

check:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

build:
    cargo build --release --locked -p mocha

sweep:
    cargo sweep --time 14
