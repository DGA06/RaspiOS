pub mod registers {
    //power management block, holds the watchdog (not documented in the BCM2711 PDF, same as Linux bcm2835_wdt)
    pub const PM_RSTC:     usize = 0xFE10_001C;
    pub const PM_WDOG:     usize = 0xFE10_0024;
}

pub mod values {
    //every write to a PM register has to contain this password in the upper bits
    pub const PM_PASSWORD:   u32 = 0x5A00_0000;
    pub const PM_RSTC_RESET: u32 = 0x0000_0102;
    pub const PM_RSTC_FULL_RESET: u32 = 0x0000_0020;
    pub const PM_WDOG_TIME_MASK:     u32 = 0x000F_FFFF;
}
