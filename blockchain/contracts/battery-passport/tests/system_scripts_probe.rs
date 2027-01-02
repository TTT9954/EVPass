#[test]
fn verifies_bundled_secp256k1_scripts() {
    let sighash = ckb_system_scripts::BUNDLED_CELL
        .get("specs/cells/secp256k1_blake160_sighash_all")
        .expect("sighash-all binary");

    let secp_data = ckb_system_scripts::BUNDLED_CELL
        .get("specs/cells/secp256k1_data")
        .expect("secp256k1 data binary");

    assert!(!sighash.is_empty());
    assert!(!secp_data.is_empty());

    println!("Sighash-all binary: {} bytes", sighash.len());
    println!("Secp256k1 data: {} bytes", secp_data.len());
}
