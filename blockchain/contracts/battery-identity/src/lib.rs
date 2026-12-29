#![no_std]

pub const IDENTITY_SIZE: usize = 138;
pub const IDENTITY_VERSION: u8 = 1;

#[derive(Debug, PartialEq)]
pub enum IdentityError {
    InvalidLength,
    UnsupportedVersion,
    EmptyBatteryId,
    EmptyManufacturerId,
    EmptyModelHash,
    EmptyCertificateHash,
    UnsupportedChemistry,
    InvalidCapacity,
    InvalidManufactureDate,
}

#[derive(Debug, PartialEq)]
pub struct BatteryIdentity {
    pub version: u8,
    pub battery_id: [u8; 32],
    pub manufacturer_id: [u8; 32],
    pub model_hash: [u8; 32],
    pub chemistry: u8,
    pub rated_capacity_wh: u32,
    pub manufacture_date: u32,
    pub certificate_hash: [u8; 32],
}

impl BatteryIdentity {
    pub fn parse(data: &[u8]) -> Result<Self, IdentityError> {
        if data.len() != IDENTITY_SIZE {
            return Err(IdentityError::InvalidLength);
        }

        let version = data[0];
        if version != IDENTITY_VERSION {
            return Err(IdentityError::UnsupportedVersion);
        }

        let battery_id = read_hash(&data[1..33]);
        let manufacturer_id = read_hash(&data[33..65]);
        let model_hash = read_hash(&data[65..97]);
        let chemistry = data[97];

        let rated_capacity_wh =
            u32::from_le_bytes(data[98..102].try_into().unwrap());

        let manufacture_date =
            u32::from_le_bytes(data[102..106].try_into().unwrap());

        let certificate_hash = read_hash(&data[106..138]);

        if is_zero(&battery_id) {
            return Err(IdentityError::EmptyBatteryId);
        }
        if is_zero(&manufacturer_id) {
            return Err(IdentityError::EmptyManufacturerId);
        }
        if is_zero(&model_hash) {
            return Err(IdentityError::EmptyModelHash);
        }
        if is_zero(&certificate_hash) {
            return Err(IdentityError::EmptyCertificateHash);
        }
        if !(1..=6).contains(&chemistry) {
            return Err(IdentityError::UnsupportedChemistry);
        }
        if rated_capacity_wh == 0 {
            return Err(IdentityError::InvalidCapacity);
        }
        if manufacture_date == 0 {
            return Err(IdentityError::InvalidManufactureDate);
        }

        Ok(Self {
            version,
            battery_id,
            manufacturer_id,
            model_hash,
            chemistry,
            rated_capacity_wh,
            manufacture_date,
            certificate_hash,
        })
    }
}

fn read_hash(data: &[u8]) -> [u8; 32] {
    let mut hash = [0u8; 32];
    hash.copy_from_slice(data);
    hash
}

fn is_zero(data: &[u8; 32]) -> bool {
    data.iter().all(|byte| *byte == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_identity() -> [u8; IDENTITY_SIZE] {
        let mut data = [0u8; IDENTITY_SIZE];

        data[0] = 1;
        data[1] = 1;
        data[33] = 2;
        data[65] = 3;
        data[97] = 1;

        data[98..102].copy_from_slice(&75_000u32.to_le_bytes());
        data[102..106].copy_from_slice(&1_735_689_600u32.to_le_bytes());

        data[106] = 4;

        data
    }

    #[test]
    fn accepts_valid_identity() {
        let data = valid_identity();
        let identity = BatteryIdentity::parse(&data).unwrap();

        assert_eq!(identity.version, 1);
        assert_eq!(identity.chemistry, 1);
        assert_eq!(identity.rated_capacity_wh, 75_000);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(
            BatteryIdentity::parse(&[0u8; 137]),
            Err(IdentityError::InvalidLength)
        );
    }

    #[test]
    fn rejects_unsupported_version() {
        let mut data = valid_identity();
        data[0] = 2;

        assert_eq!(
            BatteryIdentity::parse(&data),
            Err(IdentityError::UnsupportedVersion)
        );
    }

    #[test]
    fn rejects_empty_battery_id() {
        let mut data = valid_identity();
        data[1..33].fill(0);

        assert_eq!(
            BatteryIdentity::parse(&data),
            Err(IdentityError::EmptyBatteryId)
        );
    }

    #[test]
    fn rejects_unsupported_chemistry() {
        let mut data = valid_identity();
        data[97] = 0;

        assert_eq!(
            BatteryIdentity::parse(&data),
            Err(IdentityError::UnsupportedChemistry)
        );
    }

    #[test]
    fn rejects_zero_capacity() {
        let mut data = valid_identity();
        data[98..102].fill(0);

        assert_eq!(
            BatteryIdentity::parse(&data),
            Err(IdentityError::InvalidCapacity)
        );
    }

    #[test]
    fn rejects_empty_certificate_hash() {
        let mut data = valid_identity();
        data[106..138].fill(0);

        assert_eq!(
            BatteryIdentity::parse(&data),
            Err(IdentityError::EmptyCertificateHash)
        );
    }
}
