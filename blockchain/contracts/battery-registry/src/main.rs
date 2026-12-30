#![no_std]
#![cfg_attr(not(test), no_main)]

#[cfg(test)]
extern crate alloc;

use alloc::vec::Vec;
use ckb_std::{ckb_constants::Source, error::SysError, high_level::load_cell_data};

#[cfg(not(test))]
ckb_std::entry!(program_entry);

#[cfg(not(test))]
ckb_std::default_alloc!();

const VERSION: u8 = 1;
const HEADER_SIZE: usize = 5;
const ID_SIZE: usize = 32;

pub fn program_entry() -> i8 {
    match validate_registry() {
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

// Error 5: malformed registry data
fn parse_registry(data: &[u8]) -> Result<u32, i8> {
    if data.len() < HEADER_SIZE || data[0] != VERSION {
        return Err(5);
    }

    let count = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);

    let expected_len = HEADER_SIZE
        .checked_add((count as usize).checked_mul(ID_SIZE).ok_or(5)?)
        .ok_or(5)?;

    if data.len() != expected_len {
        return Err(5);
    }

    for id in data[HEADER_SIZE..].chunks_exact(ID_SIZE) {
        if id.iter().all(|byte| *byte == 0) {
            return Err(5);
        }
    }

    Ok(count)
}

fn validate_registry() -> Result<(), i8> {
    let input = cell_data(0, Source::GroupInput)?;
    let output = cell_data(0, Source::GroupOutput)?;

    match (input, output) {
        // Bootstrap: only an empty registry may be created.
        (None, Some(output_data)) => {
            only_one(Source::GroupOutput)?;
            let count = parse_registry(&output_data)?;

            if count != 0 {
                return Err(6);
            }

            Ok(())
        }

        // Update: append exactly one new, unique battery ID.
        (Some(input_data), Some(output_data)) => {
            only_one(Source::GroupInput)?;
            only_one(Source::GroupOutput)?;

            let old_count = parse_registry(&input_data)?;
            let new_count = parse_registry(&output_data)?;

            if new_count != old_count.checked_add(1).ok_or(6)? {
                return Err(6);
            }

            // All previous IDs must remain unchanged and in order.
            let old_ids_end = HEADER_SIZE + (old_count as usize) * ID_SIZE;

            if output_data.len() != old_ids_end + ID_SIZE
                || output_data[0] != input_data[0]
                || output_data[HEADER_SIZE..old_ids_end] != input_data[HEADER_SIZE..]
            {
                return Err(6);
            }

            let new_id = &output_data[old_ids_end..];

            // Reject an ID that already exists.
            for existing_id in input_data[HEADER_SIZE..].chunks_exact(ID_SIZE) {
                if existing_id == new_id {
                    return Err(9);
                }
            }

            Ok(())
        }

        // Registry destruction is forbidden.
        (Some(_), None) => Err(6),

        (None, None) => Err(7),
    }
}
