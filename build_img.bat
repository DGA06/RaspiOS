cargo clean
cargo rustc -- -C link-arg=--script=.\linker.lld

arm-none-eabi-objcopy -O binary -I elf32-littlearm target\armv7a-none-eabi\debug\RaspiOS .\firmware\kernel7l.img
