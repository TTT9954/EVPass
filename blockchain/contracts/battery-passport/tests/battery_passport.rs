use battery_passport::{BatteryPassport, LifecycleState, PassportError, validate_update};

fn make_passport(
    sequence: u64,
    state: LifecycleState,
    event_hash: [u8; 32],
    previous_hash: [u8; 32],
) -> BatteryPassport {
    BatteryPassport {
        version: 1,
        battery_id: [1u8; 32],
        event_sequence: sequence,
        lifecycle_state: state,
        event_hash,
        previous_event_hash: previous_hash,
    }
}

#[test]
fn accepts_valid_genesis_passport() {
    let passport = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    assert!(BatteryPassport::parse(&passport.encode()).is_ok());
}

#[test]
fn accepts_valid_lifecycle_update() {
    let current = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let next = make_passport(1, LifecycleState::Active, [10u8; 32], [9u8; 32]);

    assert!(validate_update(&current.encode(), &next.encode()).is_ok());
}

#[test]
fn rejects_invalid_data_length() {
    assert_eq!(
        BatteryPassport::parse(&[0u8; 105]),
        Err(PassportError::InvalidLength)
    );
}

#[test]
fn rejects_unsupported_version() {
    let mut data = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]).encode();

    data[0] = 2;

    assert_eq!(
        BatteryPassport::parse(&data),
        Err(PassportError::UnsupportedVersion)
    );
}

#[test]
fn rejects_empty_battery_id() {
    let mut passport = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    passport.battery_id = [0u8; 32];

    assert_eq!(
        BatteryPassport::parse(&passport.encode()),
        Err(PassportError::EmptyBatteryId)
    );
}

#[test]
fn rejects_empty_event_hash() {
    let passport = make_passport(0, LifecycleState::Registered, [0u8; 32], [0u8; 32]);

    assert_eq!(
        BatteryPassport::parse(&passport.encode()),
        Err(PassportError::EmptyEventHash)
    );
}

#[test]
fn rejects_sequence_jump() {
    let current = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let next = make_passport(2, LifecycleState::Active, [10u8; 32], [9u8; 32]);

    assert_eq!(
        validate_update(&current.encode(), &next.encode()),
        Err(PassportError::InvalidSequence)
    );
}

#[test]
fn rejects_previous_event_hash_mismatch() {
    let current = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let next = make_passport(1, LifecycleState::Active, [10u8; 32], [8u8; 32]);

    assert_eq!(
        validate_update(&current.encode(), &next.encode()),
        Err(PassportError::PreviousEventHashMismatch)
    );
}

#[test]
fn rejects_battery_id_change() {
    let current = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let mut next = make_passport(1, LifecycleState::Active, [10u8; 32], [9u8; 32]);

    next.battery_id = [2u8; 32];

    assert_eq!(
        validate_update(&current.encode(), &next.encode()),
        Err(PassportError::BatteryIdChanged)
    );
}

#[test]
fn rejects_invalid_lifecycle_transition() {
    let current = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let next = make_passport(1, LifecycleState::Recycled, [10u8; 32], [9u8; 32]);

    assert_eq!(
        validate_update(&current.encode(), &next.encode()),
        Err(PassportError::InvalidLifecycleTransition)
    );
}

#[test]
fn rejects_unchanged_event_hash() {
    let current = make_passport(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let next = make_passport(1, LifecycleState::Active, [9u8; 32], [9u8; 32]);

    assert_eq!(
        validate_update(&current.encode(), &next.encode()),
        Err(PassportError::EventHashUnchanged)
    );
}

#[test]
fn recycled_battery_cannot_be_updated() {
    let current = make_passport(1, LifecycleState::Recycled, [9u8; 32], [8u8; 32]);

    let next = make_passport(2, LifecycleState::Recycled, [10u8; 32], [9u8; 32]);

    assert_eq!(
        validate_update(&current.encode(), &next.encode()),
        Err(PassportError::InvalidLifecycleTransition)
    );
}
