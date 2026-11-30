use crate::pi::board::watchdog::{registers, values};
use crate::pi::write_reg;

//the firmware can start the watchdog before jumping to the kernel,
//if it is not stopped (or fed) the Pi resets after ~17 seconds

///sets Watchdog timer to max value
pub fn feed() {
    write_reg(registers::PM_WDOG, values::PM_WDOG_TIME_MASK);
}

pub fn stop() {
    write_reg(registers::PM_RSTC, values::PM_PASSWORD | values::PM_RSTC_RESET);
}

pub fn reset() {
    feed();
    write_reg(registers::PM_RSTC, values::PM_RSTC_FULL_RESET);
}
