#![no_std]
#![no_main]

mod pi;
mod arm_helper;

use panic_halt as _;

use pi::*;
use arm_helper::*;

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    watchdog::stop();

    auxiliary::mini_uart::init(9600);
    auxiliary::mini_uart::write_str("RaspiOS booted\n");

    let led_pin: u32 = 21;

    gpio::set_pin_function(led_pin, gpio::Function::Output);

    loop {
        gpio::set_pin(led_pin);
        auxiliary::mini_uart::write_str("LED on\n");

        milli_delay(1000);

        gpio::clear_pin(led_pin);
        auxiliary::mini_uart::write_str("LED off\n");

        milli_delay(1000);
    }
}

//entry point, placed at the start of kernel8.img by linker.lld
//Rust needs a valid stack, so the setup has to happen in assembly before kernel_main
core::arch::global_asm!(r#"
.section .text._start
.global _start
_start:
    //park every core except core 0 (the two right most bits of MPIDR_EL1 are the CPU ID)
    mrs   x0, MPIDR_EL1
    and   x0, x0, #0b11
    cbz   x0, 2f
1:  wfe
    b     1b

    //set the stack pointer
2:  adrp  x0, __stack_top
    add   x0, x0, :lo12:__stack_top
    mov   sp, x0

    //zero .bss
    adrp  x0, __bss_start
    add   x0, x0, :lo12:__bss_start
    adrp  x1, __bss_end
    add   x1, x1, :lo12:__bss_end
3:  cmp   x0, x1
    b.hs  4f
    str   xzr, [x0], #8
    b     3b

    //kernel_main never returns, park the core just in case
4:  bl    kernel_main
    b     1b
"#);
