use aarch64_cpu::registers::{Readable, Writeable};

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

pub fn wfe() {
    aarch64_cpu::asm::wfe();
}
//symbols defined in linker.lld, only their addresses are used
//taking the address with &raw const is safe since Rust 1.82, but RustRover still wants an unsafe block,
//so the functions below use one and allow(unused_unsafe) silences the compiler
unsafe extern "C" {
    static __stack_top: u8;
    static __bss_start: u8;
    static __bss_end: u8;
}

//always inlined, a function call before the stack exists could already use the stack
#[inline(always)]
#[allow(unused_unsafe)]
pub fn set_stack_pointer() {
    aarch64_cpu::registers::SP.set(unsafe { &raw const __stack_top } as u64);
}

//.bss has to be zeroed by hand, the firmware only loads the image
#[inline(never)]
#[allow(unused_unsafe)]
pub fn zero_bss() {
    let mut address = unsafe { &raw const __bss_start } as usize;
    let end = unsafe { &raw const __bss_end } as usize;

    while address < end {
        unsafe { core::ptr::write_volatile(address as *mut u8, 0) };
        address += 1;
    }
}
