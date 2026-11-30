cargo build --release --features pi4b

cargo objcopy --release -- -O binary firmware/kernel8.img

copy /y .\firmware\kernel8.img F:\