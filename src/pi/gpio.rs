use crate::pi::board::gpio::registers::*;
pub use crate::pi::board::gpio::{Function, Resistor};
use crate::pi::{read_reg, write_reg};

pub fn set_pin_function(pin: u32, func: Function) {
    if pin > 57 {
        panic!("PIN cannot be greater than 57!");
    }

    let register = match pin/10 {
        0 => GPFSEL0,
        1 => GPFSEL1,
        2 => GPFSEL2,
        3 => GPFSEL3,
        4 => GPFSEL4,
        5 => GPFSEL5,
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
        GPSET0
    }
    else {
        GPSET1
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
        GPCLR0
    }
    else {
        GPCLR1
    };

    let bit_pos = pin % 32;

    //SET/CLR registers are write-only: writing 1 affects only that pin
    write_reg(register, 1 << bit_pos);
}

pub fn set_pin_resistor(pin: u32, resistor: Resistor) {
    if pin > 57 {
        panic!("PIN cannot be greater than 57!");
    }

    let register = match pin/16 {
        0 => GPIO_PUP_PDN_CNTRL_REG0,
        1 => GPIO_PUP_PDN_CNTRL_REG1,
        2 => GPIO_PUP_PDN_CNTRL_REG2,
        3 => GPIO_PUP_PDN_CNTRL_REG3,
        _ => unreachable!()
    };

    let mut val = read_reg(register);

    //create mask and shift it to the right position
    let pin_num = pin%16;
    let mask: u32 = 0b11 << (pin_num * 2);

    //and in the NOT of the mask
    val &= !mask;

    //set OUR value
    val |= resistor.value() << (pin_num * 2);

    write_reg(register, val);
}
