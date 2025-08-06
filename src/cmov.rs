//! Implements cmov for Uint.
#![cfg(feature = "bytemuck")]

use crate::Uint;
use rostl_primitives::{cmov_body, cxchg_body, traits::{Cmov, _Cmovbase}};

impl<const BITS: usize, const LIMBS: usize> Cmov for Uint<{ BITS }, { LIMBS }> {
  #[inline]
  fn cmov(&mut self, other: &Self, choice: bool) {
    cmov_body!(self, other, choice);
  }
  #[inline]
  fn cxchg(&mut self, other: &mut Self, choice: bool) {
    cxchg_body!(self, other, choice);
  }
}

#[cfg(test)]
mod tests {
  use rouint::Uint;
  use rostl_primitives::traits::Cmov;
  
  #[test]
  fn test_cmov() {
    let mut a: Uint<128,2> = Uint::ZERO;
    let b = Uint::ONE;
    a.cmov(&b, true);
    assert_eq!(a, b);
    a = Uint::ZERO;
    a.cmov(&b, false);
    assert_eq!(a, Uint::ZERO);
    assert_eq!(b, Uint::ONE);
    a.cmov(&b, true);
    assert_eq!(a, b);
  }

  #[test]
  fn test_cxchg() {
    let mut a: Uint<128,2> = Uint::ZERO;
    let mut b = Uint::ONE;
    a.cxchg(&mut b, true);
    assert_eq!(a, Uint::ONE);
    assert_eq!(b, Uint::ZERO);
    a.cxchg(&mut b, false);
    assert_eq!(a, Uint::ONE);
    assert_eq!(b, Uint::ZERO);
    a.cxchg(&mut b, true);
    assert_eq!(a, Uint::ZERO);
    assert_eq!(b, Uint::ONE);
  }
}