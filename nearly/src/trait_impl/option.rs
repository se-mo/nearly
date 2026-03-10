use crate::nearly_eq::{NearlyEq, NearlyEqEps, NearlyEqTol, NearlyEqUlps};
use crate::nearly_ord::{NearlyOrd, NearlyOrdEps, NearlyOrdTol, NearlyOrdUlps};
use crate::tolerance::{EpsTolerance, EpsToleranceType, UlpsTolerance, UlpsToleranceType};

macro_rules! nearly_eq_option {
    ($function: path, $lhs: ident, $rhs: ident, $tol: ident) => {
        match ($lhs, $rhs) {
            (Some(lhs), Some(rhs)) => $function(lhs, rhs, $tol),
            (Some(_), None) => false,
            (None, Some(_)) => false,
            (None, None) => true,
        }
    };
}

macro_rules! nearly_lt_option {
    ($function: path, $lhs: ident, $rhs: ident, $tol: ident) => {
        match ($lhs, $rhs) {
            (Some(lhs), Some(rhs)) => $function(lhs, rhs, $tol),
            (Some(_), None) => false,
            (None, Some(_)) => true,
            (None, None) => false,
        }
    };
}

macro_rules! nearly_gt_option {
    ($function: path, $lhs: ident, $rhs: ident, $tol: ident) => {
        match ($lhs, $rhs) {
            (Some(lhs), Some(rhs)) => $function(lhs, rhs, $tol),
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => false,
        }
    };
}

///////////////
// nearly_eq //
///////////////

impl<Lhs, Rhs> NearlyEqEps<Option<Rhs>, Lhs, Rhs> for Option<Lhs>
where
    Lhs: NearlyEqEps<Rhs> + EpsTolerance<Rhs>,
{
    #[inline]
    fn nearly_eq_eps(&self, other: &Option<Rhs>, eps: &EpsToleranceType<Lhs, Rhs>) -> bool {
        nearly_eq_option!(NearlyEqEps::nearly_eq_eps, self, other, eps)
    }
}

impl<Lhs, Rhs> NearlyEqUlps<Option<Rhs>, Lhs, Rhs> for Option<Lhs>
where
    Lhs: NearlyEqUlps<Rhs> + UlpsTolerance<Rhs>,
{
    #[inline]
    fn nearly_eq_ulps(&self, other: &Option<Rhs>, ulps: &UlpsToleranceType<Lhs, Rhs>) -> bool {
        nearly_eq_option!(NearlyEqUlps::nearly_eq_ulps, self, other, ulps)
    }
}

impl<Lhs, Rhs> NearlyEqTol<Option<Rhs>, Lhs, Rhs> for Option<Lhs> where
    Lhs: NearlyEqTol<Rhs> + EpsTolerance<Rhs> + UlpsTolerance<Rhs>
{
}

impl<Lhs, Rhs> NearlyEq<Option<Rhs>, Lhs, Rhs> for Option<Lhs> where
    Lhs: NearlyEq<Rhs> + EpsTolerance<Rhs> + UlpsTolerance<Rhs>
{
}

////////////////
// nearly_ord //
////////////////

impl<Lhs, Rhs> NearlyOrdEps<Option<Rhs>, Lhs, Rhs> for Option<Lhs>
where
    Lhs: NearlyOrdEps<Rhs> + EpsTolerance<Rhs>,
{
    #[inline]
    fn nearly_lt_eps(&self, other: &Option<Rhs>, eps: &EpsToleranceType<Lhs, Rhs>) -> bool {
        nearly_lt_option!(NearlyOrdEps::nearly_lt_eps, self, other, eps)
    }

    #[inline]
    fn nearly_gt_eps(&self, other: &Option<Rhs>, eps: &EpsToleranceType<Lhs, Rhs>) -> bool {
        nearly_gt_option!(NearlyOrdEps::nearly_gt_eps, self, other, eps)
    }
}

impl<Lhs, Rhs> NearlyOrdUlps<Option<Rhs>, Lhs, Rhs> for Option<Lhs>
where
    Lhs: NearlyOrdUlps<Rhs> + UlpsTolerance<Rhs>,
{
    #[inline]
    fn nearly_lt_ulps(&self, other: &Option<Rhs>, ulps: &UlpsToleranceType<Lhs, Rhs>) -> bool {
        nearly_lt_option!(NearlyOrdUlps::nearly_lt_ulps, self, other, ulps)
    }

    #[inline]
    fn nearly_gt_ulps(&self, other: &Option<Rhs>, ulps: &UlpsToleranceType<Lhs, Rhs>) -> bool {
        nearly_gt_option!(NearlyOrdUlps::nearly_gt_ulps, self, other, ulps)
    }
}

impl<Lhs, Rhs> NearlyOrdTol<Option<Rhs>, Lhs, Rhs> for Option<Lhs> where
    Lhs: NearlyOrdTol<Rhs> + EpsTolerance<Rhs> + UlpsTolerance<Rhs>
{
}

impl<Lhs, Rhs> NearlyOrd<Option<Rhs>, Lhs, Rhs> for Option<Lhs> where
    Lhs: NearlyOrd<Rhs> + EpsTolerance<Rhs> + UlpsTolerance<Rhs>
{
}
