pub mod constants {
    pub const GPIO_FSEL0: usize = 0xFE20_0000;
    pub const GPIO_FSEL1: usize = 0xFE20_0004;
    pub const GPIO_FSEL2: usize = 0xFE20_0008;
    pub const GPIO_FSEL3: usize = 0xFE20_000C;
    pub const GPIO_FSEL4: usize = 0xFE20_0010;
    pub const GPIO_FSEL5: usize = 0xFE20_0014;

    pub const GPIO_SET0:  usize = 0xFE20_001C;
    pub const GPIO_SET1:  usize = 0xFE20_0020;

    pub const GPIO_CLR0:  usize = 0xFE20_0028;
    pub const GPIO_CLR1:  usize = 0xFE20_002C;
}

