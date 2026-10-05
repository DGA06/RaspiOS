pub mod mini_uart;

#[allow(dead_code)] //not every register is used yet
pub mod registers {
    //Auxiliary Interrupt status
    pub const AUX_IRQ: usize = 0xFE21_5000;

    //Auxiliary enables
    pub const AUX_ENABLES: usize = 0xFE21_5004;
}

//Type of Auxiliary and offset for the Registers
#[allow(dead_code)] //not every Auxiliary is used yet
#[derive(Clone, Copy)]
pub enum Type {
    MiniUart = 0,
    Spi1 = 1,
    Spi2 = 2,
}

impl Type {
    pub fn offset(self) -> u32 {
        self as u32
    }
}
