#![no_std]
#![cfg_attr(not(test), no_main)]


#[cfg(test)]
extern crate alloc;

use alloc::vec::Vec;
use battery_identity::BatteryIdentity;
use ckb_std::{
    ckb_constants::Source,
    error::SysError,
    high_level::load_cell_data,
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

fn only_one(source: Source) -> Result<(), i8> {
    if cell_data(1, source)?.is_some() {
        return Err(7);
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

