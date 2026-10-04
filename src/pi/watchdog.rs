use crate::pi::board::watchdog::constants::*;
use crate::pi::write_reg;

//the firmware can start the watchdog before jumping to the kernel,
//if it is not stopped (or fed) the Pi resets after ~17 seconds
pub fn stop() {
    write_reg(PM_RSTC, PM_PASSWORD | PM_RSTC_RESET);
}
