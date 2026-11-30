use rat_event::{ConsumedEvent, Outcome, event_flow};

#[test]
fn test_consumed() {
    assert!(!Outcome::Continue.is_consumed());
    assert!(Outcome::Changed.is_consumed());
    assert!(Outcome::Unchanged.is_consumed());

    let r: Result<Outcome, bool> = Ok(Outcome::Unchanged);
    assert!(r.is_consumed());
    let r: Result<Outcome, bool> = Ok(Outcome::Changed);
    assert!(r.is_consumed());
    let r: Result<Outcome, bool> = Ok(Outcome::Continue);
    assert!(!r.is_consumed());
    let r: Result<Outcome, bool> = Err(false);
    assert!(r.is_consumed());
}

#[test]
fn test_or_else() {
    let r = Outcome::Continue.or_else(|| Outcome::Changed);
    assert_eq!(r, Outcome::Changed);

    let r = Outcome::Changed.or_else(|| Outcome::Unchanged);
    assert_eq!(r, Outcome::Changed);
}

#[test]
fn test_or_else_try() {
    let r: Result<Outcome, ()> = Outcome::Continue.or_else_try(|| {
        event_flow!(Outcome::Changed);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Ok(Outcome::Changed));

    let r: Result<Outcome, ()> = Outcome::Changed.or_else_try(|| {
        event_flow!(Outcome::Changed);
        event_flow!(Outcome::Unchanged);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Ok(Outcome::Changed));

    let r: Result<Outcome, ()> = Outcome::Continue.or_else_try(|| {
        Err(())?;
        event_flow!(Outcome::Unchanged);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Err(()));

    let r: Result<Outcome, ()> = Outcome::Changed.or_else_try(|| {
        Err(())?;
        event_flow!(Outcome::Unchanged);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Ok(Outcome::Changed));
}

#[test]
fn test_and_then() {
    let r = Outcome::Continue.and_then(|| Outcome::Changed);
    assert_eq!(r, Outcome::Continue);

    let r = Outcome::Changed.and_then(|| Outcome::Unchanged);
    assert_eq!(r, Outcome::Changed);

    let r = Outcome::Unchanged.and_then(|| Outcome::Changed);
    assert_eq!(r, Outcome::Changed);
}

#[test]
fn test_and_then_try() {
    let r: Result<Outcome, ()> = Outcome::Continue.and_then_try(|| {
        event_flow!(Outcome::Changed);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Ok(Outcome::Continue));

    let r: Result<Outcome, ()> = Outcome::Unchanged.and_then_try(|| {
        event_flow!(Outcome::Changed);
        event_flow!(Outcome::Unchanged);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Ok(Outcome::Changed));

    let r: Result<Outcome, ()> = Outcome::Changed.and_then_try(|| {
        Err(())?;
        event_flow!(Outcome::Unchanged);
        Ok(Outcome::Continue)
    });
    assert_eq!(r, Err(()));
}
