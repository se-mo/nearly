use mockall::predicate::eq;
use nearly::{NearlyEqEps, NearlyEqUlps, NearlyOrdEps, NearlyOrdUlps};
use paste::paste;

mod common;
use common::{MockLhs, Rhs};

macro_rules! impl_test_some_some {
    ($fn: ident) => {
        paste! {
            #[test]
            fn [<nearly_ $fn _eps_some_some>]() {
                let b: Option<Rhs> = Some(Rhs(1));

                {
                    let mut a_val = MockLhs::new();
                    a_val
                        .[<expect_nearly_ $fn _eps>]()
                        .with(eq(Rhs(1)), eq(0.1))
                        .times(1)
                        .return_const(true);
                    let a: Option<MockLhs> = Some(a_val);

                    assert!(a.[<nearly_ $fn _eps>](&b, &0.1));
                }

                {
                    let mut a_val = MockLhs::new();
                    a_val
                        .[<expect_nearly_ $fn _eps>]()
                        .with(eq(Rhs(1)), eq(0.1))
                        .times(1)
                        .return_const(false);
                    let a: Option<MockLhs> = Some(a_val);

                    assert!(!a.[<nearly_ $fn _eps>](&b, &0.1));
                }
            }

            #[test]
            fn [<nearly_ $fn _ulps_some_some>]() {
                let b: Option<Rhs> = Some(Rhs(1));

                {
                    let mut a_val = MockLhs::new();
                    a_val
                        .[<expect_nearly_ $fn _ulps>]()
                        .with(eq(Rhs(1)), eq(5))
                        .times(1)
                        .return_const(true);
                    let a: Option<MockLhs> = Some(a_val);

                    assert!(a.[<nearly_ $fn _ulps>](&b, &5));
                }

                {
                    let mut a_val = MockLhs::new();
                    a_val
                        .[<expect_nearly_ $fn _ulps>]()
                        .with(eq(Rhs(1)), eq(5))
                        .times(1)
                        .return_const(false);
                    let a: Option<MockLhs> = Some(a_val);

                    assert!(!a.[<nearly_ $fn _ulps>](&b, &5));
                }
            }
        }
    };
}

impl_test_some_some!(eq);
impl_test_some_some!(lt);
impl_test_some_some!(gt);

#[test]
fn nearly_option_some_none() {
    let a: Option<MockLhs> = Some(MockLhs::new());
    let b: Option<Rhs> = None;

    assert!(!a.nearly_eq_eps(&b, &0.1));
    assert!(!a.nearly_eq_ulps(&b, &5));
    assert!(!a.nearly_lt_eps(&b, &0.1));
    assert!(!a.nearly_lt_ulps(&b, &5));
    assert!(a.nearly_gt_eps(&b, &0.1));
    assert!(a.nearly_gt_ulps(&b, &5));
}

#[test]
fn nearly_option_none_some() {
    let a: Option<MockLhs> = None;
    let b: Option<Rhs> = Some(Rhs(1));

    assert!(!a.nearly_eq_eps(&b, &0.1));
    assert!(!a.nearly_eq_ulps(&b, &5));
    assert!(a.nearly_lt_eps(&b, &0.1));
    assert!(a.nearly_lt_ulps(&b, &5));
    assert!(!a.nearly_gt_eps(&b, &0.1));
    assert!(!a.nearly_gt_ulps(&b, &5));
}

#[test]
fn nearly_option_none_none() {
    let a: Option<MockLhs> = None;
    let b: Option<Rhs> = None;

    assert!(a.nearly_eq_eps(&b, &0.1));
    assert!(a.nearly_eq_ulps(&b, &5));
    assert!(!a.nearly_lt_eps(&b, &0.1));
    assert!(!a.nearly_lt_ulps(&b, &5));
    assert!(!a.nearly_gt_eps(&b, &0.1));
    assert!(!a.nearly_gt_ulps(&b, &5));
}
