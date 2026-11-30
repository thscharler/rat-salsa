use rat_event::{ConsumedEvent, Outcome, event_flow};

#[test]
fn test_flow1() {
    assert_eq!(flow_1(), Ok(Outcome::Unchanged));
}

fn flow_1() -> Result<Outcome, ()> {
    event_flow!(Outcome::Unchanged);
    event_flow!(Outcome::Changed);

    Ok(Outcome::Continue)
}

#[test]
fn test_flow2() {
    assert_eq!(flow_2(), Outcome::Unchanged);
}

fn flow_2() -> Outcome {
    event_flow!(return Outcome::Unchanged);
    event_flow!(return Outcome::Changed);

    Outcome::Continue
}

#[test]
fn test_flow3() {
    let r = 'x: {
        event_flow!(break 'x Outcome::Unchanged);
        event_flow!(break 'x Outcome::Changed);
        Outcome::Continue
    };
    assert_eq!(r, Outcome::Unchanged);
}
