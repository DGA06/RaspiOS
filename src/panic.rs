use core::fmt::Write;
use core::panic::PanicInfo;

use crate::arm_helper::wfe;
use crate::pi::auxiliary::mini_uart;

//the mini UART has to be initialized, otherwise nothing is printed
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    //PanicInfo prints as "panicked at <file>:<line>:<column>:\n<message>"
    let _ = writeln!(mini_uart::Writer, "\nKERNEL PANIC: {info}");

    loop {
        wfe();
    }
}
