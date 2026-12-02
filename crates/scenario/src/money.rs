//! Amounts are `f64`. Equality between computed amounts goes through [`approx_eq`]
//! (DECISIONS.md "Contract (M0)").

/// Relative tolerance for comparing amounts.
pub const REL_TOLERANCE: f64 = 1e-9;

/// Whether two amounts are equal up to rounding: within [`REL_TOLERANCE`] of the larger one.
pub fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() <= REL_TOLERANCE * a.abs().max(b.abs())
}
