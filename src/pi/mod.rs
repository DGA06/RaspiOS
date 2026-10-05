#[cfg(not(any(feature = "pi4b")))]
compile_error!("No board selected! Enable a board feature, e.g. `--features pi4b`");
#[cfg(feature = "pi4b")]
use crate::pi::pi4b as board;

#[cfg(feature = "pi4b")]
mod pi4b;
pub mod gpio;
pub mod watchdog;
pub mod auxiliary;

//peripheral registers are 32 bit wide, so always access them as u32
fn read_reg(address: usize) -> u32 {
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

fn write_reg(address: usize, val: u32) {
    unsafe { core::ptr::write_volatile(address as *mut u32, val) }
}

//only changes the bits set in mask, all other (e.g. reserved) bits keep their value
fn modify_reg(address: usize, mask: u32, val: u32) {
    let current = read_reg(address);
    write_reg(address, (current & !mask) | (val & mask));
}
