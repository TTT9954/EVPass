
use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    bytes::Bytes,
    context::Context,
    ckb_types::{
        core::{ScriptHashType, TransactionBuilder},
        packed::*,
        prelude::*,
    },
};
use std::fs;

const MAX_CYCLES: u64 = 10_000_000;
const CAPACITY: u64 = 100_000_000_000;

fn setup() -> (Context, OutPoint, Script, Script) {
    let mut context = Context::default();

    let binary = fs::read(format!(
        "{}/target/riscv64imac-unknown-none-elf/release/battery-identity",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("battery-identity binary");

    let contract_out_point = context.deploy_cell(binary.into());

    let type_script = context
        .build_script_with_hash_type(
            &contract_out_point,
            ScriptHashType::Data1,
            Bytes::new(),
        )
        .expect("type script");

    let always_success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());
    let lock_script = context
        .build_script(&always_success_out_point, Bytes::new())
        .expect("lock script");

    (context, contract_out_point, type_script, lock_script)
}

fn valid_identity() -> Vec<u8> {
    let mut data = vec![0u8; 138];
    data[0] = 1;
    data[1] = 1;
    data[33] = 1;
    data[65] = 1;
    data[97] = 1;
    data[98..102].copy_from_slice(&60_000u32.to_le_bytes());
    data[102..106].copy_from_slice(&1_767_000_000u32.to_le_bytes());
    data[106] = 1;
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
fn creates_valid_identity() {
    let (mut context, _, type_script, lock) = setup();

    let input_out_point = context.create_cell(
        output_cell(&lock, None),
        Bytes::new(),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(Bytes::from(valid_identity()))
        .build();

    let tx = context.complete_tx(tx);
    context.verify_tx(&tx, MAX_CYCLES).expect("creation should pass");
}

#[test]
fn preserves_identity_on_update() {
    let (mut context, _, type_script, lock) = setup();
    let identity = Bytes::from(valid_identity());

    let input_out_point = context.create_cell(
        output_cell(&lock, Some(type_script.clone())),
        identity.clone(),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(identity)
        .build();

    let tx = context.complete_tx(tx);
    context.verify_tx(&tx, MAX_CYCLES).expect("unchanged identity should pass");
}

#[test]
fn rejects_modified_identity() {
    let (mut context, _, type_script, lock) = setup();
    let original = Bytes::from(valid_identity());

    let input_out_point = context.create_cell(
        output_cell(&lock, Some(type_script.clone())),
        original,
    );

    let mut modified = valid_identity();
    modified[98] = 2;

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(Bytes::from(modified))
        .build();

    let tx = context.complete_tx(tx);
    assert!(context.verify_tx(&tx, MAX_CYCLES).is_err());
}

#[test]
fn rejects_identity_destruction() {
    let (mut context, _, type_script, lock) = setup();

    let input_out_point = context.create_cell(
        output_cell(&lock, Some(type_script)),
        Bytes::from(valid_identity()),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .build();

    let tx = context.complete_tx(tx);
    assert!(context.verify_tx(&tx, MAX_CYCLES).is_err());
}

