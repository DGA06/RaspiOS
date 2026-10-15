use crate::pi::board::auxiliary::mini_uart::{registers::*, values::*};
use crate::pi::board::auxiliary::{registers::AUX_ENABLES, Type};
use crate::pi::board::values::CORE_CLOCK;
use crate::pi::gpio::{self, Resistor};
use crate::pi::{modify_reg, read_reg, write_reg};

//8 data bits, no parity, 1 stop bit
pub fn init(baud: u32) {
    for pin in [TXD_PIN, RXD_PIN] {
        gpio::set_pin_function(pin, PIN_FUNCTION);
        gpio::set_pin_resistor(pin, Resistor::None);
    }

    //enable the mini UART, keep the SPI bits as they are
    let enable_bit = 1 << Type::MiniUart.offset();
    modify_reg(AUX_ENABLES, enable_bit, enable_bit);

    //only the documented fields are changed, reserved bits keep their value
    modify_reg(AUX_MU_CNTL_REG, 0xFF, 0); //disable RX/TX and auto flow control while configuring
    modify_reg(AUX_MU_IER_REG, 0b11, 0); //no interrupts
    modify_reg(AUX_MU_LCR_REG, 0b1100_0001, 0b1); //DLAB off, no break, data size = 8 bit
    modify_reg(AUX_MU_MCR_REG, 0b10, 0); //RTS high

    //baud = core_clock / (8 * (reg + 1))
    modify_reg(AUX_MU_BAUD_REG, 0xFFFF, ((CORE_CLOCK / baud) / 8) - 1);

    modify_reg(AUX_MU_CNTL_REG, 0b11, 0b11); //enable Receiver and Transmitter
}

pub fn write_byte(byte: u8) {
    while read_reg(AUX_MU_LSR_REG) & LSR_TX_EMPTY == 0 {} //idle while transmit FIFO is full

    write_reg(AUX_MU_IO_REG, byte as u32);
}

pub fn write_str(s: &str) {
    for byte in s.bytes() {
        //terminals expect \r\n
        if byte == b'\n' {
            write_byte(b'\r');
        }

        write_byte(byte);
    }
}

//echoes everything in the receive-FIFO back, does nothing if nothing was received
pub fn read() {
    if !data_ready() {
        return;
    }

    write_str("echo: ");

    //reading AUX_MU_IO_REG removes the byte from the FIFO
    while data_ready() {
        write_byte((read_reg(AUX_MU_IO_REG) & 0xFF) as u8);
    }

    write_str("\n");
}

fn data_ready() -> bool {
    read_reg(AUX_MU_LSR_REG) & LSR_DATA_READY != 0
}

//lets the mini UART be used with write!/writeln! (core::fmt)
pub struct Writer;

impl core::fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write_str(s);
        Ok(())
    }
}
