use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    bytes::Bytes,
    ckb_types::{
        core::{ScriptHashType, TransactionBuilder},
        packed::*,
        prelude::*,
    },
    context::Context,
};
use std::fs;

const MAX_CYCLES: u64 = 10_000_000;
const CAPACITY: u64 = 100_000_000_000;

fn setup() -> (Context, Script, Script) {
    let mut context = Context::default();

    let binary = fs::read(format!(
        "{}/target/riscv64imac-unknown-none-elf/release/battery-registry",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("battery-registry binary");

    let contract_out_point = context.deploy_cell(binary.into());

    let type_script = context
        .build_script_with_hash_type(&contract_out_point, ScriptHashType::Data1, Bytes::new())
        .expect("registry type script");

    let always_success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());
    let lock = context
        .build_script(&always_success_out_point, Bytes::new())
        .expect("lock script");

    (context, type_script, lock)
}

fn registry_data(ids: &[[u8; 32]]) -> Vec<u8> {
    let mut data = Vec::with_capacity(5 + ids.len() * 32);
    data.push(1);
    data.extend_from_slice(&(ids.len() as u32).to_le_bytes());

    for id in ids {
        data.extend_from_slice(id);
    }

    data
}

fn output_cell(lock: &Script, type_script: Option<Script>) -> CellOutput {
    CellOutput::new_builder()
        .capacity(CAPACITY)
        .lock(lock.clone())
        .type_(type_script.pack())
        .build()
}

#[test]
fn creates_empty_registry() {
    let (mut context, type_script, lock) = setup();

    let input = context.create_cell(output_cell(&lock, None), Bytes::new());

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(Bytes::from(registry_data(&[])))
        .build();

    let tx = context.complete_tx(tx);
    context
        .verify_tx(&tx, MAX_CYCLES)
        .expect("empty registry creation should pass");
}

#[test]
fn appends_new_battery_id() {
    let (mut context, type_script, lock) = setup();

    let old_id = [1u8; 32];
    let new_id = [2u8; 32];

    let input = context.create_cell(
        output_cell(&lock, Some(type_script.clone())),
        Bytes::from(registry_data(&[old_id])),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(Bytes::from(registry_data(&[old_id, new_id])))
        .build();

    let tx = context.complete_tx(tx);
    context
        .verify_tx(&tx, MAX_CYCLES)
        .expect("new battery ID should be accepted");
}

#[test]
fn rejects_duplicate_battery_id() {
    let (mut context, type_script, lock) = setup();

    let existing_id = [1u8; 32];

    let input = context.create_cell(
        output_cell(&lock, Some(type_script.clone())),
        Bytes::from(registry_data(&[existing_id])),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(Bytes::from(registry_data(&[existing_id, existing_id])))
        .build();

    let tx = context.complete_tx(tx);
    assert!(context.verify_tx(&tx, MAX_CYCLES).is_err());
}

#[test]
fn rejects_modified_existing_id() {
    let (mut context, type_script, lock) = setup();

    let original_id = [1u8; 32];
    let modified_id = [3u8; 32];
    let new_id = [2u8; 32];

    let input = context.create_cell(
        output_cell(&lock, Some(type_script.clone())),
        Bytes::from(registry_data(&[original_id])),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(Bytes::from(registry_data(&[modified_id, new_id])))
        .build();

    let tx = context.complete_tx(tx);
    assert!(context.verify_tx(&tx, MAX_CYCLES).is_err());
}

#[test]
fn rejects_registry_destruction() {
    let (mut context, type_script, lock) = setup();

    let id = [1u8; 32];

    let input = context.create_cell(
        output_cell(&lock, Some(type_script)),
        Bytes::from(registry_data(&[id])),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input, 0))
        .build();

    let tx = context.complete_tx(tx);
    assert!(context.verify_tx(&tx, MAX_CYCLES).is_err());
}
