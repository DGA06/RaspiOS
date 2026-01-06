use crate::pi::pi4b::gpio::constants::*;

pub mod pi4b;

pub struct GPIO;

impl GPIO {
    pub fn set_output(pin: u32) {
        if pin > 57 {
            panic!("PIN cannot be greater than 57!");
        }
        let reg = pin/10;
        let register = match reg {
            0 => GPIO_FSEL0,
            1 => GPIO_FSEL1,
            2 => GPIO_FSEL2,
            3 => GPIO_FSEL3,
            4 => GPIO_FSEL4,
            5 => GPIO_FSEL5,
            _ => {GPIO_FSEL0}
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