#![no_std]
#![no_main]

mod pi;
mod arm_helper;
mod panic;

use pi::*;
use arm_helper::*;

//entry point, placed at the start of kernel8.img by linker.lld
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    //the firmware doesn't set up a stack, so this has to happen before anything else
    set_stack_pointer();

    //park every core except core 0
    if get_cpu_id() != 0 {
        loop {
            wfe();
        }
    }

    zero_bss();

    kernel_main()
}

#[inline(never)]
fn kernel_main() -> ! {
    //stop watchdog for init
    watchdog::stop();

    //mini_uart must be initialized for proper panic handling!!! Do this always at the start!!!
    auxiliary::mini_uart::init(9600);
    auxiliary::mini_uart::write_str("RaspiOS booted\n");

    let led_pin: u32 = 21;

    gpio::set_pin_function(led_pin, gpio::Function::Output);

    //restart watchdog
    watchdog::reset();
    loop {
        gpio::set_pin(led_pin);
        auxiliary::mini_uart::write_str("LED on\n");

        milli_delay(1000);

        auxiliary::mini_uart::read();

        gpio::clear_pin(led_pin);
        auxiliary::mini_uart::write_str("LED off\n");

        milli_delay(1000);

        auxiliary::mini_uart::read();

        watchdog::feed();
    }
}
