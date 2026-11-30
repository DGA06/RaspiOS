use aarch64_cpu::asm;
use aarch64_cpu::registers::{ReadWriteable, Readable, Writeable};

pub fn get_cpu_id() -> u64 {
    aarch64_cpu::registers::MPIDR_EL1.get() & 0b11 //the two right most bits are the CPU ID
}

pub fn get_current_el() -> u64 {
    let mut value = aarch64_cpu::registers::CurrentEL.get();
    value = value >> 2;
    value & 0b11
}

#[allow(unused_unsafe)]
pub fn switch_to_el1(entry_point: extern "C" fn() -> !) -> ! {
    //Ohne die beiden Bits darf EL1 nicht auf den Physical Timer und Counter zugreifen.
    aarch64_cpu::registers::CNTHCTL_EL2.modify(aarch64_cpu::registers::CNTHCTL_EL2::EL1PCEN.val(1));
    aarch64_cpu::registers::CNTHCTL_EL2.modify(aarch64_cpu::registers::CNTHCTL_EL2::EL1PCTEN.val(1));

    //damit der virtuelle Counter keinen Offset hat.
    aarch64_cpu::registers::CNTVOFF_EL2.set(0);

    //damit EL1 in AArch64 läuft. Alles andere auf 0, also kein Trapping und keine Virtualisierung.
    aarch64_cpu::registers::HCR_EL2.write(aarch64_cpu::registers::HCR_EL2::RW.val(1));

    //MMU aus, Caches aus, Little Endian
    aarch64_cpu::registers::SCTLR_EL1.set(0x30D0_0800);

    //Nach dem Wechsel benutzt EL1 seinen eigenen Stack Pointer, und der ist sonst undefiniert.
    unsafe {
        aarch64_cpu::registers::SP_EL1.set((&raw const __stack_top) as u64);
    }

    /*
    beschreibt den Zustand, in dem EL1 startet:
    - Mode = EL1h (EL1 mit eigenem SP_EL1)
    - D, A, I und F maskiert. Die IRQs gibst du erst später frei, wenn Vektortabelle und GIC stehen.
    */
    aarch64_cpu::registers::SPSR_EL2.write(aarch64_cpu::registers::SPSR_EL2::M::EL1h);
    aarch64_cpu::registers::SPSR_EL2.modify(aarch64_cpu::registers::SPSR_EL2::D::Masked);
    aarch64_cpu::registers::SPSR_EL2.modify(aarch64_cpu::registers::SPSR_EL2::A::Masked);
    aarch64_cpu::registers::SPSR_EL2.modify(aarch64_cpu::registers::SPSR_EL2::I::Masked);
    aarch64_cpu::registers::SPSR_EL2.modify(aarch64_cpu::registers::SPSR_EL2::F::Masked);

    //die Adresse der EL1-Einstiegsfunktion.
    aarch64_cpu::registers::ELR_EL2.set(entry_point as u64);

    asm::eret()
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
