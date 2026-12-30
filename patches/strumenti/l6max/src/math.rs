//! What the two engines share.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

/// 2^x, about 0.1 cents of error.
#[inline(always)]
pub fn exp2(x: f32) -> f32 {
    let x = x.max(-60.0).min(60.0);
    let whole = (x + 64.0) as i32 - 64;
    let f = x - whole as f32;
    let m = 1.0 + f * (0.693_147_2 + f * (0.240_226_5 + f * (0.055_803_3 + f * (0.009_010_2 + f * 0.001_812_8))));
    m * f32::from_bits(((whole + 127) as u32) << 23)
}

/// The square root.
#[inline(always)]
pub fn root(x: f32) -> f32 {
    #[cfg(target_arch = "arm")]
    {
        let y: f32;
        unsafe {
            core::arch::asm!("vsqrt.f32 {y}, {x}", y = lateout(sreg) y, x = in(sreg) x, options(pure, nomem, nostack));
        }
        y
    }
    #[cfg(not(target_arch = "arm"))]
    x.sqrt()
}
