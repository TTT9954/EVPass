#![no_std]
#![cfg_attr(not(test), no_main)]

#[cfg(test)]
extern crate alloc;

use alloc::vec::Vec;

use battery_passport::{BatteryPassport, LifecycleState, validate_update};

use ckb_std::{
    ckb_constants::Source,
    error::SysError,
    high_level::{load_cell_data, load_cell_lock_hash, load_cell_type_hash, load_script},
};

#[cfg(not(test))]
ckb_std::entry!(program_entry);

#[cfg(not(test))]
ckb_std::default_alloc!();

const IDENTITY_DATA_SIZE: usize = 138;

// Error 5: Invalid Passport data
// Error 6: Invalid Passport update
// Error 7: Invalid cell count or destruction
// Error 8: CKB syscall failure
// Error 10: Invalid Identity reference or script args

pub fn program_entry() -> i8 {
    match validate_passport_cell() {
        Ok(()) => 0,
        Err(code) => code,
    }
}

fn cell_data(index: usize, source: Source) -> Result<Option<Vec<u8>>, i8> {
    match load_cell_data(index, source) {
        Ok(data) => Ok(Some(data)),
        Err(SysError::IndexOutOfBound) => Ok(None),
        Err(_) => Err(8),
    }
}

fn only_one(source: Source) -> Result<(), i8> {
    if cell_data(1, source)?.is_some() {
        return Err(7);
    }

    Ok(())
}

fn verify_identity_reference(battery_id: &[u8; 32]) -> Result<[u8; 32], i8> {
    let script = load_script().map_err(|_| 8)?;
    let args = script.args().raw_data();

    if args.len() != 32 {
        return Err(10);
    }

    let mut expected_type_hash = [0u8; 32];
    expected_type_hash.copy_from_slice(args.as_ref());

    let mut index = 0;
    let mut manufacturer_id: Option<[u8; 32]> = None;

    loop {
        match load_cell_type_hash(index, Source::CellDep) {
            Ok(Some(type_hash)) => {
                if type_hash == expected_type_hash {
                    if manufacturer_id.is_some() {
                        return Err(10);
                    }

                    let data = load_cell_data(index, Source::CellDep).map_err(|_| 8)?;

                    if data.len() != IDENTITY_DATA_SIZE
                        || data[0] != 1
                        || &data[1..33] != battery_id
                    {
                        return Err(10);
                    }

                    let mut id = [0u8; 32];
                    id.copy_from_slice(&data[33..65]);

                    if id.iter().all(|byte| *byte == 0) {
                        return Err(10);
                    }

                    manufacturer_id = Some(id);
                }

                index += 1;
            }
            Ok(None) => index += 1,
            Err(SysError::IndexOutOfBound) => break,
            Err(_) => return Err(8),
        }
    }

    manufacturer_id.ok_or(10)
}

fn validate_passport_cell() -> Result<(), i8> {
    let input = cell_data(0, Source::GroupInput)?;
    let output = cell_data(0, Source::GroupOutput)?;

    match (input, output) {
        // Initial Passport creation
        (None, Some(output_data)) => {
            only_one(Source::GroupOutput)?;

            let passport = BatteryPassport::parse(&output_data).map_err(|_| 5)?;

            if passport.event_sequence != 0
                || passport.lifecycle_state != LifecycleState::Registered
            {
                return Err(5);
            }

            // Verify the corresponding existing Identity Cell.
            let manufacturer_id = verify_identity_reference(&passport.battery_id)?;

            if !has_manufacturer_input(&manufacturer_id)? {
                return Err(9);
            }

            Ok(())
        }

        // Existing Passport update
        (Some(input_data), Some(output_data)) => {
            only_one(Source::GroupInput)?;
            only_one(Source::GroupOutput)?;

            validate_update(&input_data, &output_data).map_err(|_| 6)?;

            // The input Cell's Lock Script authorizes spending.
            // The output Lock can represent a new owner.

            Ok(())
        }

        // Passport destruction is prohibited.
        (Some(_), None) => Err(7),

        (None, None) => Err(7),
    }
}

fn has_manufacturer_input(manufacturer_id: &[u8; 32]) -> Result<bool, i8> {
    let mut index = 0;

    loop {
        match load_cell_lock_hash(index, Source::Input) {
            Ok(lock_hash) => {
                if &lock_hash == manufacturer_id {
                    return Ok(true);
                }
                index += 1;
            }
            Err(SysError::IndexOutOfBound) => return Ok(false),
            Err(_) => return Err(8),
        }
    }
}
