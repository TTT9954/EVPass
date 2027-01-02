use battery_passport::{BatteryPassport, LifecycleState};

use ckb_testtool::{
    bytes::Bytes,
    ckb_crypto::secp::{Generator, Privkey},
    ckb_types::{
        core::{
            DepType, ScriptHashType, TransactionBuilder, TransactionView as CoreTransactionView,
        },
        packed::*,
        prelude::*,
    },
    context::Context,
};

const MAX_CYCLES: u64 = 20_000_000;
const CAPACITY: u64 = 100_000_000_000;

fn setup() -> (Context, Script, OutPoint, OutPoint) {
    let mut context = Context::default();

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

    let binary = std::fs::read(
        root.join("target")
            .join("riscv64imac-unknown-none-elf")
            .join("release")
            .join("battery-passport"),
    )
    .expect("battery-passport binary");

    let passport_out_point = context.deploy_cell(binary.into());

    let passport_type = context
        .build_script_with_hash_type(&passport_out_point, ScriptHashType::Data1, Bytes::new())
        .expect("passport type script");

    let sighash_binary = ckb_system_scripts::BUNDLED_CELL
        .get("specs/cells/secp256k1_blake160_sighash_all")
        .expect("sighash-all binary");

    let secp_data_binary = ckb_system_scripts::BUNDLED_CELL
        .get("specs/cells/secp256k1_data")
        .expect("secp256k1 data binary");

    let sighash_out_point = context.deploy_cell(sighash_binary.to_vec().into());

    let secp_data_out_point = context.deploy_cell(secp_data_binary.to_vec().into());

    (
        context,
        passport_type,
        sighash_out_point,
        secp_data_out_point,
    )
}

fn standard_lock_deps(sighash_out: &OutPoint, secp_data_out: &OutPoint) -> Vec<CellDep> {
    let sighash_dep = CellDep::new_builder()
        .out_point(sighash_out.clone())
        .dep_type(DepType::Code)
        .build();

    let secp_data_dep = CellDep::new_builder()
        .out_point(secp_data_out.clone())
        .dep_type(DepType::Code)
        .build();

    vec![sighash_dep, secp_data_dep]
}

fn owner_lock(context: &mut Context, sighash_out_point: &OutPoint, key: &Privkey) -> Script {
    let public_key = key.pubkey().expect("public key");
    let serialized = public_key.serialize();

    let mut hasher = ckb_testtool::ckb_hash::new_blake2b();
    hasher.update(&serialized);

    let mut hash = [0u8; 32];
    hasher.finalize(&mut hash);

    // CKB standard lock uses the first 20 bytes of Blake2b.
    let args = Bytes::from(hash[..20].to_vec());

    context
        .build_script_with_hash_type(sighash_out_point, ScriptHashType::Data, args)
        .expect("owner lock script")
}

fn output_cell(lock: &Script, type_script: Script) -> CellOutput {
    CellOutput::new_builder()
        .capacity(CAPACITY)
        .lock(lock.clone())
        .type_(Some(type_script).pack())
        .build()
}

fn passport_data(
    sequence: u64,
    state: LifecycleState,
    event_hash: [u8; 32],
    previous_hash: [u8; 32],
) -> Bytes {
    Bytes::from(
        BatteryPassport {
            version: 1,
            battery_id: [1u8; 32],
            event_sequence: sequence,
            lifecycle_state: state,
            event_hash,
            previous_event_hash: previous_hash,
        }
        .encode()
        .to_vec(),
    )
}

fn sign_transaction(
    tx: CoreTransactionView,
    placeholder: &WitnessArgs,
    key: &Privkey,
) -> CoreTransactionView {
    let witness_bytes = placeholder.as_bytes();

    let mut hasher = ckb_testtool::ckb_hash::new_blake2b();

    hasher.update(tx.hash().as_slice());
    hasher.update(&(witness_bytes.len() as u64).to_le_bytes());
    hasher.update(witness_bytes.as_ref());

    let mut message_hash = [0u8; 32];
    hasher.finalize(&mut message_hash);

    let message: ckb_testtool::ckb_crypto::secp::Message = message_hash.into();

    let signature = key
        .sign_recoverable(&message)
        .expect("transaction signature");

    let signed_witness = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(signature.serialize())).pack())
        .build();

    tx.as_advanced_builder()
        .set_witnesses(vec![signed_witness.as_bytes().pack()])
        .build()
}

#[test]
fn accepts_owner_signed_passport_update() {
    let (mut context, passport_type, sighash_out, secp_data_out) = setup();

    let owner_key = Generator::random_privkey();

    let lock = owner_lock(&mut context, &sighash_out, &owner_key);

    let current_data = passport_data(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]);

    let next_data = passport_data(1, LifecycleState::Active, [10u8; 32], [9u8; 32]);

    let input_out_point =
        context.create_cell(output_cell(&lock, passport_type.clone()), current_data);

    // Standard CKB sighash-all requires a 65-byte placeholder.
    let placeholder = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(vec![0u8; 65])).pack())
        .build();

    let sighash_dep = CellDep::new_builder()
        .out_point(sighash_out)
        .dep_type(DepType::Code)
        .build();

    let secp_data_dep = CellDep::new_builder()
        .out_point(secp_data_out)
        .dep_type(DepType::Code)
        .build();

    let tx = TransactionBuilder::default()
        .cell_dep(sighash_dep)
        .cell_dep(secp_data_dep)
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, passport_type))
        .output_data(next_data)
        .witness(placeholder.as_bytes().pack())
        .build();

    // Complete dependencies before signing.
    let tx = context.complete_tx(tx);

    let signed_tx = sign_transaction(tx, &placeholder, &owner_key);

    context
        .verify_tx(&signed_tx, MAX_CYCLES)
        .expect("valid owner signature should authorize Passport update");
}

#[test]
fn rejects_wrong_owner_signature() {
    let (mut context, passport_type, sighash_out, secp_data_out) = setup();

    let owner = Generator::random_privkey();
    let attacker = Generator::random_privkey();

    let lock = owner_lock(&mut context, &sighash_out, &owner);

    let input_out_point = context.create_cell(
        output_cell(&lock, passport_type.clone()),
        passport_data(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]),
    );

    let placeholder = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(vec![0u8; 65])).pack())
        .build();

    let tx = TransactionBuilder::default()
        .cell_deps(standard_lock_deps(&sighash_out, &secp_data_out).pack())
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, passport_type))
        .output_data(passport_data(
            1,
            LifecycleState::Active,
            [10u8; 32],
            [9u8; 32],
        ))
        .witness(placeholder.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);
    let signed = sign_transaction(tx, &placeholder, &attacker);

    assert!(context.verify_tx(&signed, MAX_CYCLES).is_err());
}

#[test]
fn rejects_missing_owner_signature() {
    let (mut context, passport_type, sighash_out, secp_data_out) = setup();

    let owner = Generator::random_privkey();
    let lock = owner_lock(&mut context, &sighash_out, &owner);

    let input_out_point = context.create_cell(
        output_cell(&lock, passport_type.clone()),
        passport_data(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]),
    );

    let placeholder = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(vec![0u8; 65])).pack())
        .build();

    let tx = TransactionBuilder::default()
        .cell_deps(standard_lock_deps(&sighash_out, &secp_data_out).pack())
        .input(CellInput::new(input_out_point, 0))
        .output(output_cell(&lock, passport_type))
        .output_data(passport_data(
            1,
            LifecycleState::Active,
            [10u8; 32],
            [9u8; 32],
        ))
        .witness(placeholder.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);

    assert!(
        context.verify_tx(&tx, MAX_CYCLES).is_err(),
        "missing owner signature must be rejected"
    );
}

#[test]
fn accepts_authorized_ownership_transfer() {
    let (mut context, passport_type, sighash_out, secp_data_out) = setup();

    let old_owner = Generator::random_privkey();
    let new_owner = Generator::random_privkey();

    let old_lock = owner_lock(&mut context, &sighash_out, &old_owner);
    let new_lock = owner_lock(&mut context, &sighash_out, &new_owner);

    let input = context.create_cell(
        output_cell(&old_lock, passport_type.clone()),
        passport_data(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]),
    );

    let placeholder = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(vec![0u8; 65])).pack())
        .build();

    let tx = TransactionBuilder::default()
        .cell_deps(standard_lock_deps(&sighash_out, &secp_data_out).pack())
        .input(CellInput::new(input, 0))
        .output(output_cell(&new_lock, passport_type))
        .output_data(passport_data(
            1,
            LifecycleState::Active,
            [10u8; 32],
            [9u8; 32],
        ))
        .witness(placeholder.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);
    let signed = sign_transaction(tx, &placeholder, &old_owner);

    context
        .verify_tx(&signed, MAX_CYCLES)
        .expect("current owner should authorize transfer");
}

#[test]
fn rejects_unauthorized_ownership_transfer() {
    let (mut context, passport_type, sighash_out, secp_data_out) = setup();

    let old_owner = Generator::random_privkey();
    let attacker = Generator::random_privkey();

    let old_lock = owner_lock(&mut context, &sighash_out, &old_owner);
    let attacker_lock = owner_lock(&mut context, &sighash_out, &attacker);

    let input = context.create_cell(
        output_cell(&old_lock, passport_type.clone()),
        passport_data(0, LifecycleState::Registered, [9u8; 32], [0u8; 32]),
    );

    let placeholder = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(vec![0u8; 65])).pack())
        .build();

    let tx = TransactionBuilder::default()
        .cell_deps(standard_lock_deps(&sighash_out, &secp_data_out).pack())
        .input(CellInput::new(input, 0))
        .output(output_cell(&attacker_lock, passport_type))
        .output_data(passport_data(
            1,
            LifecycleState::Active,
            [10u8; 32],
            [9u8; 32],
        ))
        .witness(placeholder.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);
    let signed = sign_transaction(tx, &placeholder, &attacker);

    assert!(context.verify_tx(&signed, MAX_CYCLES).is_err());
}

#[test]
fn accepts_update_signed_by_new_owner() {
    let (mut context, passport_type, sighash_out, secp_data_out) = setup();

    let new_owner = Generator::random_privkey();
    let new_lock = owner_lock(&mut context, &sighash_out, &new_owner);

    let input = context.create_cell(
        output_cell(&new_lock, passport_type.clone()),
        passport_data(1, LifecycleState::Active, [10u8; 32], [9u8; 32]),
    );

    let placeholder = WitnessArgs::new_builder()
        .lock(Some(Bytes::from(vec![0u8; 65])).pack())
        .build();

    let tx = TransactionBuilder::default()
        .cell_deps(standard_lock_deps(&sighash_out, &secp_data_out).pack())
        .input(CellInput::new(input, 0))
        .output(output_cell(&new_lock, passport_type))
        .output_data(passport_data(
            2,
            LifecycleState::Maintenance,
            [11u8; 32],
            [10u8; 32],
        ))
        .witness(placeholder.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);
    let signed = sign_transaction(tx, &placeholder, &new_owner);

    context
        .verify_tx(&signed, MAX_CYCLES)
        .expect("new owner should authorize subsequent update");
}
