#[allow(dead_code)] //not every register is used yet
pub mod registers {
    //Mini UART I/O Data
    pub const AUX_MU_IO_REG:   usize = 0xFE21_5040;

    //Mini UART Interrupt Enable
    pub const AUX_MU_IER_REG:  usize = 0xFE21_5044;

    //Mini UART Interrupt Identify
    pub const AUX_MU_IIR_REG:  usize = 0xFE21_5048;

    //Mini UART Line Control
    pub const AUX_MU_LCR_REG:  usize = 0xFE21_504C;

    //Mini UART Modem Control
    pub const AUX_MU_MCR_REG:  usize = 0xFE21_5050;

    //Mini UART Line Status
    pub const AUX_MU_LSR_REG:  usize = 0xFE21_5054;

    //Mini UART Modem Status
    pub const AUX_MU_MSR_REG:  usize = 0xFE21_5058;

    //Mini UART Scratch
    pub const AUX_MU_SCRATCH:  usize = 0xFE21_505C;

    //Mini UART Extra Control
    pub const AUX_MU_CNTL_REG: usize = 0xFE21_5060;

    //Mini UART Extra Status
    pub const AUX_MU_STAT_REG: usize = 0xFE21_5064;

    //Mini UART Baudrate
    pub const AUX_MU_BAUD_REG: usize = 0xFE21_5068;
}

pub mod values {
    use crate::pi::gpio::Function;

    //GPIO 14/15 on Alt5 are TXD1/RXD1
    pub const TXD_PIN: u32 = 14;
    pub const RXD_PIN: u32 = 15;
    pub const PIN_FUNCTION: Function = Function::Alt5;

    //LSR: transmitter can accept at least one byte
    pub const LSR_TX_EMPTY: u32 = 1 << 5;

    //LSR: receive FIFO holds at least one byte
    pub const LSR_DATA_READY: u32 = 1 << 0;
}
