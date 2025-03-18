#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

const GPIO_FSEL0: u32 = 0xFE20_0000;
const GPIO_FSEL1: u32 = 0xFE20_0004;
const GPIO_FSEL2: u32 = 0xFE20_0008;

const GPIO_SET0:  u32 = 0xFE20_001C;
const GPIO_CLR0:  u32 = 0xFE20_0028;

struct GPIO;

impl GPIO {
    pub fn set_output(pin: u32) {
        let reg = pin/10;
        let register = match reg {
            0 => GPIO_FSEL0,
            1 => GPIO_FSEL1,
            2 => GPIO_FSEL2,
            _ => panic!("register could not be calculated, PIN number cannot be greater than 29!"),
        };

        let mut val: u32;

        unsafe {
            val = core::ptr::read_volatile(register as *mut u32);
        }

        //create mask
        let mut mask: u32 = 0b111;

        //shift the mask to the right position
        let pin_num = pin%10;
        mask = mask << pin_num * 3;

        //and in the NOT of the mask
        val = val & !mask;

        //set OUR value
        val |= 1 << pin_num *3;

        unsafe {
            core::ptr::write_volatile(register as *mut u32, val);
        }
    }

    pub fn set(pin: u32) {
        let bit_pos = pin;

        let mut val: u32;

        unsafe {
            val = core::ptr::read_volatile(GPIO_SET0 as *mut u32);
        }

        val |= 1 << bit_pos;

        unsafe {
            core::ptr::write_volatile(GPIO_SET0 as *mut u32, val);
        }
    }

    pub fn clear(pin: u32) {
        let bit_pos = pin;

        let mut val: u32;

        unsafe {
            val = core::ptr::read_volatile(GPIO_CLR0 as *mut u32);
        }

        val |= 1 << bit_pos;

        unsafe {
            core::ptr::write_volatile(GPIO_CLR0 as *mut u32, val);
        }
    }
}

#[link_section = ".text._start"]
#[no_mangle]
pub extern "C" fn _start() -> ! {
    GPIO::set_output(21);

    GPIO::set(21);

    loop {
        /*
        GPIO::set(21);

        for _ in 0..50000 {
            unsafe {
                asm!("nop");
            }
        }

        GPIO::clear(21);

        for _ in 0..50000 {
            unsafe {
                asm!("nop");
            }
        }
        */
    }

    GPIO::clear(21);
}

#[panic_handler]
fn panic (_info: &PanicInfo) -> ! {
    loop{}
}