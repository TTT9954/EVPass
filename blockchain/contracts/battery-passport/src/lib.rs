#![no_std]

pub const PASSPORT_VERSION: u8 = 1;
pub const PASSPORT_DATA_SIZE: usize = 106;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    Registered,
    Active,
    Maintenance,
    Retired,
    Recycled,
}

impl LifecycleState {
    pub fn from_code(code: u8) -> Result<Self, PassportError> {
        match code {
            0 => Ok(Self::Registered),
            1 => Ok(Self::Active),
            2 => Ok(Self::Maintenance),
            3 => Ok(Self::Retired),
            4 => Ok(Self::Recycled),
            _ => Err(PassportError::UnsupportedLifecycleState),
        }
    }

    pub fn code(self) -> u8 {
        match self {
            Self::Registered => 0,
            Self::Active => 1,
            Self::Maintenance => 2,
            Self::Retired => 3,
            Self::Recycled => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassportError {
    InvalidLength,
    UnsupportedVersion,
    EmptyBatteryId,
    UnsupportedLifecycleState,
    EmptyEventHash,
    InvalidGenesisState,
    InvalidGenesisPreviousHash,
    MissingPreviousEventHash,
    BatteryIdChanged,
    InvalidSequence,
    SequenceOverflow,
    PreviousEventHashMismatch,
    EventHashUnchanged,
    InvalidLifecycleTransition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryPassport {
    pub version: u8,
    pub battery_id: [u8; 32],
    pub event_sequence: u64,
    pub lifecycle_state: LifecycleState,
    pub event_hash: [u8; 32],
    pub previous_event_hash: [u8; 32],
}

impl BatteryPassport {
    pub fn parse(data: &[u8]) -> Result<Self, PassportError> {
        if data.len() != PASSPORT_DATA_SIZE {
            return Err(PassportError::InvalidLength);
        }

        if data[0] != PASSPORT_VERSION {
            return Err(PassportError::UnsupportedVersion);
        }

        let battery_id: [u8; 32] = data[1..33]
            .try_into()
            .map_err(|_| PassportError::InvalidLength)?;

        if is_zero(&battery_id) {
            return Err(PassportError::EmptyBatteryId);
        }

        let event_sequence = u64::from_le_bytes(
            data[33..41]
                .try_into()
                .map_err(|_| PassportError::InvalidLength)?,
        );

        let lifecycle_state = LifecycleState::from_code(data[41])?;

        let event_hash: [u8; 32] = data[42..74]
            .try_into()
            .map_err(|_| PassportError::InvalidLength)?;

        let previous_event_hash: [u8; 32] = data[74..106]
            .try_into()
            .map_err(|_| PassportError::InvalidLength)?;

        if is_zero(&event_hash) {
            return Err(PassportError::EmptyEventHash);
        }

        if event_sequence == 0 {
            if lifecycle_state != LifecycleState::Registered {
                return Err(PassportError::InvalidGenesisState);
            }

            if !is_zero(&previous_event_hash) {
                return Err(PassportError::InvalidGenesisPreviousHash);
            }
        } else if is_zero(&previous_event_hash) {
            return Err(PassportError::MissingPreviousEventHash);
        }

        Ok(Self {
            version: PASSPORT_VERSION,
            battery_id,
            event_sequence,
            lifecycle_state,
            event_hash,
            previous_event_hash,
        })
    }

    pub fn encode(&self) -> [u8; PASSPORT_DATA_SIZE] {
        let mut data = [0u8; PASSPORT_DATA_SIZE];

        data[0] = self.version;
        data[1..33].copy_from_slice(&self.battery_id);
        data[33..41].copy_from_slice(&self.event_sequence.to_le_bytes());
        data[41] = self.lifecycle_state.code();
        data[42..74].copy_from_slice(&self.event_hash);
        data[74..106].copy_from_slice(&self.previous_event_hash);

        data
    }
}

pub fn validate_update(current_data: &[u8], next_data: &[u8]) -> Result<(), PassportError> {
    let current = BatteryPassport::parse(current_data)?;
    let next = BatteryPassport::parse(next_data)?;

    if current.battery_id != next.battery_id {
        return Err(PassportError::BatteryIdChanged);
    }

    let expected_sequence = current
        .event_sequence
        .checked_add(1)
        .ok_or(PassportError::SequenceOverflow)?;

    if next.event_sequence != expected_sequence {
        return Err(PassportError::InvalidSequence);
    }

    if next.previous_event_hash != current.event_hash {
        return Err(PassportError::PreviousEventHashMismatch);
    }

    if next.event_hash == current.event_hash {
        return Err(PassportError::EventHashUnchanged);
    }

    if !valid_transition(current.lifecycle_state, next.lifecycle_state) {
        return Err(PassportError::InvalidLifecycleTransition);
    }

    Ok(())
}

fn valid_transition(from: LifecycleState, to: LifecycleState) -> bool {
    if from == to {
        return from != LifecycleState::Recycled;
    }

    matches!(
        (from, to),
        (LifecycleState::Registered, LifecycleState::Active)
            | (LifecycleState::Registered, LifecycleState::Maintenance)
            | (LifecycleState::Registered, LifecycleState::Retired)
            | (LifecycleState::Active, LifecycleState::Maintenance)
            | (LifecycleState::Active, LifecycleState::Retired)
            | (LifecycleState::Maintenance, LifecycleState::Active)
            | (LifecycleState::Maintenance, LifecycleState::Retired)
            | (LifecycleState::Retired, LifecycleState::Recycled)
    )
}

fn is_zero(data: &[u8]) -> bool {
    data.iter().all(|byte| *byte == 0)
}
