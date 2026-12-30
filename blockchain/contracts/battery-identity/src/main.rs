#![no_std]
#![cfg_attr(not(test), no_main)]

#[cfg(test)]
extern crate alloc;

use alloc::vec::Vec;
use battery_identity::BatteryIdentity;
use ckb_std::{
    ckb_constants::Source,
    error::SysError,
    high_level::{load_cell_data, load_cell_lock_hash, load_cell_type_hash, load_script,},
};

#[cfg(not(test))]
ckb_std::entry!(program_entry);

#[cfg(not(test))]
ckb_std::default_alloc!();

pub fn program_entry() -> i8 {
    match validate_identity_cell() {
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

fn registry_cell_data(
    expected_hash: &[u8; 32],
    source: Source,
) -> Result<Vec<u8>, i8> {
    let mut index = 0;
    let mut found: Option<Vec<u8>> = None;

    loop {
        match load_cell_type_hash(index, source) {
            Ok(Some(type_hash)) => {
                if &type_hash == expected_hash {
                    if found.is_some() {
                        return Err(10);
                    }
                    found = cell_data(index, source)?;
                }
                index += 1;
            }
            Ok(None) => index += 1,
            Err(SysError::IndexOutOfBound) => break,
            Err(_) => return Err(8),
        }
    }

    found.ok_or(10)
}

fn only_one(source: Source) -> Result<(), i8> {
    if cell_data(1, source)?.is_some() {
        return Err(7);
    }
    Ok(())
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

fn verify_registry_append(battery_id: &[u8]) -> Result<(), i8> {
    let script = load_script().map_err(|_| 8)?;
    let args = script.args().raw_data();

    if args.len() != 32 {
        return Err(10);
    }

    let mut registry_hash = [0u8; 32];
    registry_hash.copy_from_slice(args.as_ref());

    let old_data = registry_cell_data(&registry_hash, Source::Input)?;
    let new_data = registry_cell_data(&registry_hash, Source::Output)?;

    if old_data.len() < 5 || new_data.len() != old_data.len() + 32 {
        return Err(10);
    }

    let old_count = u32::from_le_bytes([
        old_data[1], old_data[2], old_data[3], old_data[4],
    ]);

    let new_count = u32::from_le_bytes([
        new_data[1], new_data[2], new_data[3], new_data[4],
    ]);

    if old_data[0] != 1
        || new_data[0] != 1
        || new_count != old_count.checked_add(1).ok_or(10)?
        || new_data[5..old_data.len()] != old_data[5..]
        || new_data[old_data.len()..] != *battery_id
    {
        return Err(10);
    }

    Ok(())
}

fn validate_identity_cell() -> Result<(), i8> {
    let input = cell_data(0, Source::GroupInput)?;
    let output = cell_data(0, Source::GroupOutput)?;

    match (input, output) {
        (None, Some(output_data)) => {
            only_one(Source::GroupOutput)?;

            BatteryIdentity::parse(&output_data).map_err(|_| 5)?;

            let mut manufacturer_id = [0u8; 32];
            manufacturer_id.copy_from_slice(&output_data[33..65]);

            if !has_manufacturer_input(&manufacturer_id)? {
                return Err(9);
            }

            verify_registry_append(&output_data[1..33])?;

            Ok(())
        }

        (Some(input_data), Some(output_data)) => {
            only_one(Source::GroupInput)?;
            only_one(Source::GroupOutput)?;

            BatteryIdentity::parse(&output_data).map_err(|_| 5)?;

            if input_data != output_data {
                return Err(6);
            }

            Ok(())
        }

        (Some(_), None) => Err(6),
        (None, None) => Err(7),
    }
}
