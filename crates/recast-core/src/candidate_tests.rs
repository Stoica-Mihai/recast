use super::*;

#[test]
fn results_past_the_limit_are_counted_and_not_kept() {
    let limit = ResultLimit::new(2);
    assert_eq!((limit.admit("a"), limit.admit("b")), (Some("a"), Some("b")));
    assert!(limit.check().is_ok(), "two of two");
    assert_eq!((limit.admit("c"), limit.admit("d")), (None, None));
    assert!(matches!(limit.check(), Err(Error::TooManyFiles { count: 4, limit: 2 })));
}
