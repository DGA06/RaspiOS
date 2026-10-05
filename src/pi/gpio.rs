use crate::pi::board::gpio::registers::*;
pub use crate::pi::board::gpio::Function;
use crate::pi::{read_reg, write_reg};

pub fn set_pin_function(pin: u32, func: Function) {
    if pin > 57 {
        panic!("PIN cannot be greater than 57!");
    }

    let register = match pin/10 {
        0 => GPIO_FSEL0,
        1 => GPIO_FSEL1,
        2 => GPIO_FSEL2,
        3 => GPIO_FSEL3,
        4 => GPIO_FSEL4,
        5 => GPIO_FSEL5,
        _ => unreachable!()
    };

    let mut val = read_reg(register);

    //create mask and shift it to the right position
    let pin_num = pin%10;
    let mask: u32 = 0b111 << (pin_num * 3);

    //and in the NOT of the mask
    val &= !mask;

    //set OUR value
    val |= func.value() << (pin_num * 3);

    write_reg(register, val);
}

pub fn set_pin(pin: u32) {
    if pin > 57 {
        panic!("PIN cannot be greater than 57!");
    }

    let register = if pin <= 31 {
        GPIO_SET0
    }
    else {
        GPIO_SET1
    };

    let bit_pos = pin % 32;

    //SET/CLR registers are write-only: writing 1 affects only that pin
    write_reg(register, 1 << bit_pos);
}

pub fn clear_pin(pin: u32) {
    if pin > 57 {
        panic!("PIN cannot be greater than 57!");
    }

    let register = if pin <= 31 {
        GPIO_CLR0
    }
    else {
        GPIO_CLR1
    };

    let bit_pos = pin % 32;

    //SET/CLR registers are write-only: writing 1 affects only that pin
    write_reg(register, 1 << bit_pos);
}
