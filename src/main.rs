#![no_std]
#![no_main]
#![allow(unused_imports)]

mod pi;
mod arm_helper;

use panic_halt as _;

use pi::GPIO;
use arm_helper::*;

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    if get_cpu_id() != 0 {
        loop {
            wfe();
        }
    }

    let led_pin: u32 = 21;

    GPIO::set_output(led_pin);

    loop {
        GPIO::set(led_pin);

        milli_delay(1000);

        GPIO::clear(led_pin);

        milli_delay(1000);
    }
}
