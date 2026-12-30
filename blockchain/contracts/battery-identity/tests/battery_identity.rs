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

fn setup() -> (Context, Script, Script, Script) {
    let mut context = Context::default();

    let identity_binary = fs::read(format!(
        "{}/target/riscv64imac-unknown-none-elf/release/battery-identity",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("battery-identity binary");

    let identity_out_point = context.deploy_cell(identity_binary.into());

    let registry_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("battery-registry")
        .join("target")
        .join("riscv64imac-unknown-none-elf")
        .join("release")
        .join("battery-registry");

    let registry_binary =
        fs::read(registry_path).expect("battery-registry binary");

    let registry_out_point = context.deploy_cell(registry_binary.into());

    let registry_type_script = context
        .build_script_with_hash_type(
            &registry_out_point,
            ScriptHashType::Data1,
            Bytes::new(),
        )
        .expect("registry type script");

    let registry_hash = registry_type_script.calc_script_hash();

    let identity_type_script = context
        .build_script_with_hash_type(
            &identity_out_point,
            ScriptHashType::Data1,
            Bytes::from(registry_hash.as_slice().to_vec()),
        )
        .expect("identity type script");

    let always_success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    let lock_script = context
        .build_script(&always_success_out_point, Bytes::new())
        .expect("lock script");

    (
        context,
        identity_type_script,
        registry_type_script,
        lock_script,
    )
}

fn valid_identity(manufacturer_id: &[u8]) -> Vec<u8> {
    assert_eq!(manufacturer_id.len(), 32);

    let mut data = vec![0u8; 138];
    data[0] = 1;
    data[1] = 1;
    data[33..65].copy_from_slice(manufacturer_id);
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
fn creates_valid_identity_with_manufacturer_input() {
    let (mut context, type_script, registry_type_script, lock) = setup();

    let manufacturer_hash = lock.calc_script_hash();

    let identity_data = valid_identity(manufacturer_hash.as_slice());
    let identity = Bytes::from(identity_data.clone());

    let manufacturer_input =
        context.create_cell(output_cell(&lock, None), Bytes::new());

    let registry_input_data = Bytes::from(vec![1, 0, 0, 0, 0]);

    let registry_input = context.create_cell(
        output_cell(&lock, Some(registry_type_script.clone())),
        registry_input_data,
    );

    let mut registry_output_data = vec![1, 1, 0, 0, 0];
    registry_output_data.extend_from_slice(&identity_data[1..33]);

    let tx = TransactionBuilder::default()
        .input(CellInput::new(manufacturer_input, 0))
        .input(CellInput::new(registry_input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(identity)
        .output(output_cell(&lock, Some(registry_type_script)))
        .output_data(Bytes::from(registry_output_data))
        .build();

    let tx = context.complete_tx(tx);

    context
        .verify_tx(&tx, MAX_CYCLES)
        .expect("authorized atomic registration should pass");
}

#[test]
fn rejects_creation_without_manufacturer_input() {
    let (mut context, type_script, _, lock) = setup();

    let unauthorized_manufacturer_id = [2u8; 32];
    let identity = Bytes::from(valid_identity(&unauthorized_manufacturer_id));

    let input_out_point = context.create_cell(output_cell(&lock, None), Bytes::new());

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(identity)
        .build();

    let tx = context.complete_tx(tx);
    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "registration without manufacturer input must fail"
    );
}

#[test]
fn preserves_identity_on_update() {
    let (mut context, type_script, _, lock) = setup();

    let manufacturer_hash = lock.calc_script_hash();
    let identity = Bytes::from(valid_identity(manufacturer_hash.as_slice()));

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
    context
        .verify_tx(&tx, MAX_CYCLES)
        .expect("unchanged identity should pass");
}

#[test]
fn rejects_modified_identity() {
    let (mut context, type_script, _, lock) = setup();

    let manufacturer_hash = lock.calc_script_hash();
    let original = Bytes::from(valid_identity(manufacturer_hash.as_slice()));

    let input_out_point =
        context.create_cell(output_cell(&lock, Some(type_script.clone())), original);

    let mut modified = valid_identity(manufacturer_hash.as_slice());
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
    let (mut context, type_script, _, lock) = setup();

    let manufacturer_hash = lock.calc_script_hash();
    let identity = Bytes::from(valid_identity(manufacturer_hash.as_slice()));

    let input_out_point = context.create_cell(output_cell(&lock, Some(type_script)), identity);

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .build();

    let tx = context.complete_tx(tx);
    assert!(context.verify_tx(&tx, MAX_CYCLES).is_err());
}

#[test]
fn rejects_identity_creation_without_registry_update() {
    let (mut context, type_script, _, lock) = setup();

    let manufacturer_hash = lock.calc_script_hash();
    let identity = Bytes::from(valid_identity(manufacturer_hash.as_slice()));

    let manufacturer_input =
        context.create_cell(output_cell(&lock, None), Bytes::new());

    let tx = TransactionBuilder::default()
        .input(CellInput::new(manufacturer_input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(identity)
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "identity creation without registry update must fail"
    );
}

#[test]
fn rejects_registry_with_mismatched_battery_id() {
    let (mut context, type_script, registry_type_script, lock) = setup();

    let manufacturer_hash = lock.calc_script_hash();
    let identity_data = valid_identity(manufacturer_hash.as_slice());
    let identity = Bytes::from(identity_data.clone());

    let manufacturer_input =
        context.create_cell(output_cell(&lock, None), Bytes::new());

    let registry_input = context.create_cell(
        output_cell(&lock, Some(registry_type_script.clone())),
        Bytes::from(vec![1, 0, 0, 0, 0]),
    );

    // Deliberately append a different Battery ID.
    let mut registry_output_data = vec![1, 1, 0, 0, 0];
    registry_output_data.extend_from_slice(&[2u8; 32]);

    let tx = TransactionBuilder::default()
        .input(CellInput::new(manufacturer_input, 0))
        .input(CellInput::new(registry_input, 0))
        .output(output_cell(&lock, Some(type_script)))
        .output_data(identity)
        .output(output_cell(&lock, Some(registry_type_script)))
        .output_data(Bytes::from(registry_output_data))
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "registry Battery ID must match the identity Battery ID"
    );
}