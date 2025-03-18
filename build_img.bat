cargo clean
cargo rustc -- -C link-arg=--script=.\linker.lld

arm-none-eabi-objcopy -O binary target\armv7a-none-eabi\debug\RaspiOS .\firmware\kernel7.img
