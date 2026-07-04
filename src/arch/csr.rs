#[macro_export]
macro_rules! csr {
    ($csr:expr) => {{
        let mut value: u64;
        unsafe {
            ::core::arch::asm!(concat!("csrr {}, ", $csr), out(reg) value);
        }
        value
    }};

    ($csr: expr, $val: expr) => {
        unsafe {
            ::core::arch::asm!(concat!("csrw ", $csr, ", t0"), in("t0") $val);
        }
    };
}
