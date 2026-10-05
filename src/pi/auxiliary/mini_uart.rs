use crate::pi::board::auxiliary::mini_uart::{registers::*, values::*};
use crate::pi::board::auxiliary::{registers::AUX_ENABLES, Type};
use crate::pi::board::values::CORE_CLOCK;
use crate::pi::gpio::{self, Resistor};
use crate::pi::{read_reg, write_reg};

//8 data bits, no parity, 1 stop bit
pub fn init(baud: u32) {
    for pin in [TXD_PIN, RXD_PIN] {
        gpio::set_pin_function(pin, PIN_FUNCTION);
        gpio::set_pin_resistor(pin, Resistor::None);
    }

    //enable the mini UART, keep the SPI bits as they are
    write_reg(AUX_ENABLES, read_reg(AUX_ENABLES) | 1 << Type::MiniUart.offset());

    write_reg(AUX_MU_CNTL_REG, 0); //disable RX/TX while configuring
    write_reg(AUX_MU_IER_REG, 0); //no interrupts
    write_reg(AUX_MU_LCR_REG, 0b10000001); //Baudrate access and data size = 8
    write_reg(AUX_MU_MCR_REG, 0);

    //baud = core_clock / (8 * (reg + 1))
    write_reg(AUX_MU_BAUD_REG, ((CORE_CLOCK / baud) / 8) - 1);

    write_reg(AUX_MU_LCR_REG, 0b1); //disable Baudrate access

    write_reg(AUX_MU_CNTL_REG, 0b11); //enable Receiver and Transmitter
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
