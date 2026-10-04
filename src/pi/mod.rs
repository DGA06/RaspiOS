#[cfg(not(any(feature = "pi4b")))]
compile_error!("No board selected! Enable a board feature, e.g. `--features pi4b`");

#[cfg(feature = "pi4b")]
mod pi4b;
#[cfg(feature = "pi4b")]
use crate::pi::pi4b::gpio::constants::*;
#[cfg(feature = "pi4b")]
use crate::pi::pi4b::watchdog::constants::*;

pub struct Gpio;

impl Gpio {
    pub fn set_output(pin: u32) {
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
        val |= 1 << (pin_num * 3);

        write_reg(register, val);
    }

    pub fn set(pin: u32) {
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

    pub fn clear(pin: u32) {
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
}

pub struct Watchdog;

impl Watchdog {
    //the firmware can start the watchdog before jumping to the kernel,
    //if it is not stopped (or fed) the Pi resets after ~17 seconds
    pub fn stop() {
        write_reg(PM_RSTC, PM_PASSWORD | PM_RSTC_RESET);
    }
}

//peripheral registers are 32 bit wide, so always access them as u32
fn read_reg(address: usize) -> u32 {
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

fn write_reg(address: usize, val: u32) {
    unsafe { core::ptr::write_volatile(address as *mut u32, val) }
}
