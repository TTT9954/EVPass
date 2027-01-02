use battery_passport::{BatteryPassport, LifecycleState};
use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    bytes::Bytes,
    ckb_types::{
        core::{DepType, ScriptHashType, TransactionBuilder},
        packed::*,
        prelude::*,
    },
    context::Context,
};
use std::{fs, path::Path};

const MAX_CYCLES: u64 = 10_000_000;
const CAPACITY: u64 = 100_000_000_000;

fn setup() -> (Context, Script, Script, Script) {
    let mut context = Context::default();

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let passport_binary = fs::read(
        root.join("target")
            .join("riscv64imac-unknown-none-elf")
            .join("release")
            .join("battery-passport"),
    )
    .expect("battery-passport binary");

    let passport_out_point = context.deploy_cell(passport_binary.into());

    let identity_binary = fs::read(
        root.join("..")
            .join("battery-identity")
            .join("target")
            .join("riscv64imac-unknown-none-elf")
            .join("release")
            .join("battery-identity"),
    )
    .expect("battery-identity binary");

    let identity_out_point = context.deploy_cell(identity_binary.into());

    let identity_type_script = context
        .build_script_with_hash_type(&identity_out_point, ScriptHashType::Data1, Bytes::new())
        .expect("identity type script");

    let identity_hash = identity_type_script.calc_script_hash();

    let passport_type_script = context
        .build_script_with_hash_type(
            &passport_out_point,
            ScriptHashType::Data1,
            Bytes::from(identity_hash.as_slice().to_vec()),
        )
        .expect("passport type script");

    let always_success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    let lock_script = context
        .build_script(&always_success_out_point, Bytes::new())
        .expect("lock script");

    (
        context,
        passport_type_script,
        identity_type_script,
        lock_script,
    )
}

fn output_cell(lock: &Script, type_script: Option<Script>) -> CellOutput {
    CellOutput::new_builder()
        .capacity(CAPACITY)
        .lock(lock.clone())
        .type_(type_script.pack())
        .build()
}

fn identity_data(battery_id: &[u8; 32], manufacturer_id: &[u8; 32]) -> Bytes {
    let mut data = vec![0u8; 138];

    data[0] = 1;
    data[1..33].copy_from_slice(battery_id);
    data[33..65].copy_from_slice(manufacturer_id);
    data[65] = 1;
    data[97] = 1;
    data[98..102].copy_from_slice(&60_000u32.to_le_bytes());
    data[102..106].copy_from_slice(&1_767_000_000u32.to_le_bytes());
    data[106] = 1;

    Bytes::from(data)
}

fn passport_data(
    battery_id: [u8; 32],
    sequence: u64,
    state: LifecycleState,
    event_hash: [u8; 32],
    previous_hash: [u8; 32],
) -> Bytes {
    Bytes::from(
        BatteryPassport {
            version: 1,
            battery_id,
            event_sequence: sequence,
            lifecycle_state: state,
            event_hash,
            previous_event_hash: previous_hash,
        }
        .encode()
        .to_vec(),
    )
}

fn create_identity_cell(
    context: &mut Context,
    lock: &Script,
    identity_type_script: &Script,
    battery_id: &[u8; 32],
    manufacturer_id: &[u8; 32],
) -> OutPoint {
    context.create_cell(
        output_cell(lock, Some(identity_type_script.clone())),
        identity_data(battery_id, manufacturer_id),
    )
}

fn identity_cell_dep(out_point: OutPoint) -> CellDep {
    CellDep::new_builder()
        .out_point(out_point)
        .dep_type(DepType::Code)
        .build()
}

#[test]
fn creates_passport_with_authorized_identity() {
    let (mut context, passport_type, identity_type, lock) = setup();

    let battery_id = [1u8; 32];
    let manufacturer_hash = lock.calc_script_hash();

    let mut manufacturer_id = [0u8; 32];
    manufacturer_id.copy_from_slice(manufacturer_hash.as_slice());

    let manufacturer_input = context.create_cell(output_cell(&lock, None), Bytes::new());

    let identity_out_point = create_identity_cell(
        &mut context,
        &lock,
        &identity_type,
        &battery_id,
        &manufacturer_id,
    );

    let identity_dep = identity_cell_dep(identity_out_point);

    let tx = TransactionBuilder::default()
        .cell_deps(vec![identity_dep].pack())
        .input(CellInput::new(manufacturer_input, 0))
        .output(output_cell(&lock, Some(passport_type)))
        .output_data(passport_data(
            battery_id,
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ))
        .build();

    let tx = context.complete_tx(tx);

    context
        .verify_tx(&tx, MAX_CYCLES)
        .expect("authorized Passport creation should pass");
}

#[test]
fn rejects_creation_without_identity_dependency() {
    let (mut context, passport_type, identity_type, lock) = setup();

    let battery_id = [1u8; 32];
    let manufacturer_hash = lock.calc_script_hash();

    let mut manufacturer_id = [0u8; 32];
    manufacturer_id.copy_from_slice(manufacturer_hash.as_slice());

    let manufacturer_input = context.create_cell(output_cell(&lock, None), Bytes::new());

    // Identity exists in the test context but is deliberately
    // not included as a transaction CellDep.
    let _identity_out_point = create_identity_cell(
        &mut context,
        &lock,
        &identity_type,
        &battery_id,
        &manufacturer_id,
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(manufacturer_input, 0))
        .output(output_cell(&lock, Some(passport_type)))
        .output_data(passport_data(
            battery_id,
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ))
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "Passport creation without Identity dependency must fail"
    );
}

#[test]
fn rejects_mismatched_identity_battery_id() {
    let (mut context, passport_type, identity_type, lock) = setup();

    let battery_id = [1u8; 32];
    let different_battery_id = [2u8; 32];

    let manufacturer_hash = lock.calc_script_hash();

    let mut manufacturer_id = [0u8; 32];
    manufacturer_id.copy_from_slice(manufacturer_hash.as_slice());

    let manufacturer_input = context.create_cell(output_cell(&lock, None), Bytes::new());

    let identity_out_point = create_identity_cell(
        &mut context,
        &lock,
        &identity_type,
        &different_battery_id,
        &manufacturer_id,
    );

    let tx = TransactionBuilder::default()
        .cell_deps(vec![identity_cell_dep(identity_out_point)].pack())
        .input(CellInput::new(manufacturer_input, 0))
        .output(output_cell(&lock, Some(passport_type)))
        .output_data(passport_data(
            battery_id,
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ))
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "Identity Battery ID must match Passport Battery ID"
    );
}

#[test]
fn rejects_creation_without_manufacturer_authorization() {
    let (mut context, passport_type, identity_type, lock) = setup();

    let battery_id = [1u8; 32];
    let unauthorized_manufacturer = [7u8; 32];

    let manufacturer_input = context.create_cell(output_cell(&lock, None), Bytes::new());

    let identity_out_point = create_identity_cell(
        &mut context,
        &lock,
        &identity_type,
        &battery_id,
        &unauthorized_manufacturer,
    );

    let tx = TransactionBuilder::default()
        .cell_deps(vec![identity_cell_dep(identity_out_point)].pack())
        .input(CellInput::new(manufacturer_input, 0))
        .output(output_cell(&lock, Some(passport_type)))
        .output_data(passport_data(
            battery_id,
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ))
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "Unauthorized manufacturer must not create Passport"
    );
}

#[test]
fn accepts_valid_lifecycle_update() {
    let (mut context, passport_type, _, lock) = setup();

    let battery_id = [1u8; 32];

    let input_out_point = context.create_cell(
        output_cell(&lock, Some(passport_type.clone())),
        passport_data(
            battery_id,
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, Some(passport_type)))
        .output_data(passport_data(
            battery_id,
            1,
            LifecycleState::Active,
            [10u8; 32],
            [9u8; 32],
        ))
        .build();

    let tx = context.complete_tx(tx);

    context
        .verify_tx(&tx, MAX_CYCLES)
        .expect("valid lifecycle update should pass");
}

#[test]
fn rejects_invalid_lifecycle_update() {
    let (mut context, passport_type, _, lock) = setup();

    let battery_id = [1u8; 32];

    let input_out_point = context.create_cell(
        output_cell(&lock, Some(passport_type.clone())),
        passport_data(
            battery_id,
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, Some(passport_type)))
        .output_data(passport_data(
            battery_id,
            2,
            LifecycleState::Active,
            [10u8; 32],
            [9u8; 32],
        ))
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "Invalid event sequence must be rejected"
    );
}

#[test]
fn rejects_passport_destruction() {
    let (mut context, passport_type, _, lock) = setup();

    let input_out_point = context.create_cell(
        output_cell(&lock, Some(passport_type)),
        passport_data(
            [1u8; 32],
            0,
            LifecycleState::Registered,
            [9u8; 32],
            [0u8; 32],
        ),
    );

    let tx = TransactionBuilder::default()
        .input(CellInput::new(input_out_point, 0))
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "Passport destruction must be rejected"
    );
}
