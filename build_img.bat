cargo clean
cargo build --release

cargo objcopy --release -- -O binary firmware/kernel8.img