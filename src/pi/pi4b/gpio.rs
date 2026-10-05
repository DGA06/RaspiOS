pub mod registers {
    //GPIO Function Select 0-5
    pub const GPFSEL0: usize = 0xFE20_0000;
    pub const GPFSEL1: usize = 0xFE20_0004;
    pub const GPFSEL2: usize = 0xFE20_0008;
    pub const GPFSEL3: usize = 0xFE20_000C;
    pub const GPFSEL4: usize = 0xFE20_0010;
    pub const GPFSEL5: usize = 0xFE20_0014;

    //GPIO Pin Output Set 0-1
    pub const GPSET0:  usize = 0xFE20_001C;
    pub const GPSET1:  usize = 0xFE20_0020;

    //GPIO Pin Output Clear 0-1
    pub const GPCLR0:  usize = 0xFE20_0028;
    pub const GPCLR1:  usize = 0xFE20_002C;

    //GPIO Pull-up / Pull-down Register 0-1
    pub const GPIO_PUP_PDN_CNTRL_REG0: usize = 0xFE20_00E4;
    pub const GPIO_PUP_PDN_CNTRL_REG1: usize = 0xFE20_00E8;
    pub const GPIO_PUP_PDN_CNTRL_REG2: usize = 0xFE20_00EC;
    pub const GPIO_PUP_PDN_CNTRL_REG3: usize = 0xFE20_00F0;
}

//Function for the FSEL Registers
#[allow(dead_code)] //not every function is used yet
#[derive(Clone, Copy)]
pub enum Function {
    Input = 0b000,
    Output = 0b001,
    Alt0 = 0b100,
    Alt1 = 0b101,
    Alt2 = 0b110,
    Alt3 = 0b111,
    Alt4 = 0b011,
    Alt5 = 0b010,
}

impl Function {
    pub fn value(self) -> u32 {
        self as u32
    }
}

//Resistor for the Pull-up / Pull-down Registers
#[allow(dead_code)] //not every resistor is used yet
#[derive(Clone, Copy)]
pub enum Resistor {
    None = 0b00,
    PullUp = 0b01,
    PullDown = 0b10,
}

impl Resistor {
    pub fn value(self) -> u32 {
        self as u32
    }
}

