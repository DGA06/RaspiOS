use aarch64_cpu::registers::Readable;

#[allow(dead_code)] //currently only used in the _start assembly
pub fn get_cpu_id() -> u64 {
    aarch64_cpu::registers::MPIDR_EL1.get() & 0b11 //the two right most bits are the CPU ID
}

pub fn milli_delay(millis: u64) {
    let start = aarch64_cpu::registers::CNTPCT_EL0.get();
    let freq = aarch64_cpu::registers::CNTFRQ_EL0.get() & 0xFFFF_FFFF; //only the right 32 bit are relevant, frequency in Hz
    let cycles = millis.saturating_mul(freq) / 1000; //multiply first so no precision is lost

    //elapsed time via wrapping_sub stays correct even if the counter wraps around
    while aarch64_cpu::registers::CNTPCT_EL0.get().wrapping_sub(start) < cycles {}
}

#[allow(dead_code)] //currently only used in the _start assembly
pub fn wfe() {
    aarch64_cpu::asm::wfe();
}