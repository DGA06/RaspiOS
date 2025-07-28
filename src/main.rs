#![no_std]
#![no_main]

use aarch64_cpu::asm::nop;
use aarch64_cpu::registers::Readable;
use panic_halt as _;

const GPIO_FSEL0: u32 = 0xFE20_0000;
const GPIO_FSEL1: u32 = 0xFE20_0004;
const GPIO_FSEL2: u32 = 0xFE20_0008;
const GPIO_FSEL3: u32 = 0xFE20_000c;
const GPIO_FSEL4: u32 = 0xFE20_0010;

const GPIO_SET0:  u32 = 0xFE20_001C;
const GPIO_SET1:  u32 = 0xFE20_0020;

const GPIO_CLR0:  u32 = 0xFE20_0028;
const GPIO_CLR1:  u32 = 0xFE20_002c;

struct GPIO;

impl GPIO {
    pub fn set_output(pin: u32) {
        let reg = pin/10;
        let register = match reg {
            0 => GPIO_FSEL0,
            1 => GPIO_FSEL1,
            2 => GPIO_FSEL2,
            3 => GPIO_FSEL3,
            4 => GPIO_FSEL4,
            _ => panic!("register could not be calculated, PIN cannot be greater than 29!"),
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
        let register = if pin <= 31 {
            GPIO_SET0
        }
        else {
            GPIO_SET1
        };

        let bit_pos = pin;

        let mut val: u32;

        unsafe {
            val = core::ptr::read_volatile(register as *mut u32);
        }

        val |= 1 << bit_pos;

        unsafe {
            core::ptr::write_volatile(register as *mut u32, val);
        }
    }

    pub fn clear(pin: u32) {
        let register = if pin <= 31 {
            GPIO_CLR0
        }
        else {
            GPIO_CLR1
        };

        let bit_pos = pin;

        let mut val: u32;

        unsafe {
            val = core::ptr::read_volatile(register as *mut u32);
        }

        val |= 1 << bit_pos;

        unsafe {
            core::ptr::write_volatile(register as *mut u32, val);
        }
    }
}

#[no_mangle]
#[link_section = ".text._start"]
pub extern "C" fn _start() -> ! {
    if get_cpu_id() != 0 {
        loop {
            aarch64_cpu::asm::wfe();
        }
    }

    GPIO::set_output(21);

    loop {
        GPIO::set(21);

        for _ in 0..5000 {
            nop();
        }

        GPIO::clear(21);

        for _ in 0..5000 {
            nop();
        }
    }
}

fn get_cpu_id() -> u64 {
    aarch64_cpu::registers::MPIDR_EL1.get() & 0b11
}