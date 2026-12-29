# EVPass — Battery Identity Cell Design

## 1. Purpose

The Battery Identity Cell represents the permanent identity of an EV battery on Nervos CKB.

It establishes a verifiable link between the physical battery and its digital identity.

## 2. Identity Data Structure

| Field | Data Type | Description |
|---|---|---|
| version | uint8 | Data structure version |
| battery_id | bytes32 | Unique battery identifier |
| manufacturer_id | bytes32 | Manufacturer identifier |
| model_hash | bytes32 | Hash of battery model specifications |
| chemistry | uint8 | Battery chemistry code |
| rated_capacity_wh | uint32 | Rated capacity in Wh |
| manufacture_date | uint32 | Unix timestamp |
| certificate_hash | bytes32 | Manufacturer certificate hash |

## 3. Chemistry Codes

| Code | Chemistry |
|---|---|
| 0 | Reserved |
| 1 | LFP |
| 2 | NMC |
| 3 | NCA |
| 4 | LMO |
| 5 | LCO |
| 6 | Other |

## 4. Binary Data Layout

| Field | Size |
|---|---:|
| version | 1 byte |
| battery_id | 32 bytes |
| manufacturer_id | 32 bytes |
| model_hash | 32 bytes |
| chemistry | 1 byte |
| rated_capacity_wh | 4 bytes |
| manufacture_date | 4 bytes |
| certificate_hash | 32 bytes |
| **Total** | **138 bytes** |

All integer fields use little-endian encoding.

The initial format uses fixed-width fields to simplify parsing in Rust and CKB scripts.

## 5. CKB Cell Architecture

**Cell:** Battery Identity Cell

- Lock Script: Manufacturer authorization for initial registration.
- Type Script: Validates identity data and permitted transitions.
- Cell Data: Serialized identity structure.

The identity must remain unchanged after registration.

## 6. Validation Rules

1. Data version must be supported.
2. Battery ID must not be zero.
3. Manufacturer ID must not be zero.
4. Model hash must not be zero.
5. Chemistry code must be supported.
6. Rated capacity must be greater than zero.
7. Manufacture date must be valid.
8. Certificate hash must not be zero.
9. Identity fields cannot be modified after registration.

## 7. Registration Authorization

The manufacturer must authorize initial registration.

The registration transaction creates:

- One Battery Identity Cell.
- One owner-controlled Battery Passport Cell.

The owner controls the passport independently from the manufacturer's identity authorization.

## 8. Duplicate Registration Protection

A duplicate battery ID must not be registered.

This requires an explicit on-chain uniqueness mechanism, such as a registry Cell with a controlled update mechanism. A simple Type Script cannot independently search all historical CKB Cells.

## 9. Security Considerations

- Never store private keys in Cell Data.
- Verify manufacturer authorization.
- Preserve identity across transactions.
- Use cryptographic hashes for certificates and specifications.
- Keep detailed battery telemetry off-chain.

## 10. Implementation Scope

Initial implementation:

1. Rust data structure.
2. Serialization and deserialization.
3. Field validation.
4. Unit tests.
5. CKB-VM contract tests.
6. Testnet registration.

## 11. Status

Design specification: Draft v1.0.

Implementation: Not started.