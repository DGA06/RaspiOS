#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

mod boot {
    use core::arch::global_asm;

    global_asm!(
        ".section .text._start"
    );
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        //turn PIN 21 into an output
        core::ptr::write_volatile(0x3F20_0008 as *mut u32, 1 << 3);

        loop {
            //turn PIN on
            core::ptr::write_volatile(0x3F20_001C as *mut u32, 1 << 21);

            for _ in 0..50000 {
                asm!("nop");
            }

            //turn PIN off
            core::ptr::write_volatile(0x3F20_028 as *mut u32, 1 << 21);

            for _ in 0..50000 {
                asm!("nop");
            }
        }
    }
}

#[panic_handler]
fn panic (_info: &PanicInfo) -> ! {
    loop{}
}