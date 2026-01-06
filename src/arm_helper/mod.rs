use aarch64_cpu::registers::Readable;

pub fn get_cpu_id() -> u64 {
    aarch64_cpu::registers::MPIDR_EL1.get() & 0b11 //the two right most bits are the CPU ID
}

pub fn milli_delay(millis: u64) {
    let start = aarch64_cpu::registers::CNTPCT_EL0.get();
    let freq = (aarch64_cpu::registers::CNTFRQ_EL0.get() & 0xFFFF_FFFF /*only the right 32 bit are relevant*/) / 1000; // Frequency in cycles per milliseconds
    let cycles = millis * freq;

    while start + cycles > aarch64_cpu::registers::CNTPCT_EL0.get() {}
}

pub fn wfe() {
    aarch64_cpu::asm::wfe();
}