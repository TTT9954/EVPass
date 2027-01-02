# EVPass

**Verifiable EV Battery Identity and Lifecycle Passport on Nervos CKB**

EVPass is an open-source prototype exploring how Nervos Common Knowledge Base (CKB) can support verifiable electric-vehicle (EV) battery identity, registration, ownership and lifecycle records. The project combines CKB smart contracts with a React web interface.

> **Project status:** The Battery Identity, Battery Registry and Battery Passport contracts have been implemented, compiled for the CKB RISC-V target and tested locally. The React frontend is implemented and its production build and ESLint checks pass. The contracts have **not yet been deployed to CKB Testnet**, and the frontend is **not yet connected to live CKB data or a production backend**. Dashboard and battery values currently shown in the UI are sample data.

## Contents

- [Project goals](#project-goals)
- [What is implemented](#what-is-implemented)
- [Architecture](#architecture)
- [Smart contracts](#smart-contracts)
- [Battery Passport data model](#battery-passport-data-model)
- [Frontend](#frontend)
- [Repository structure](#repository-structure)
- [Development setup](#development-setup)
- [Build and test](#build-and-test)
- [Verification results](#verification-results)
- [Security and data considerations](#security-and-data-considerations)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

## Project goals

EVPass aims to provide a verifiable record for an EV battery across its useful life. The prototype focuses on:

1. **Battery identity:** establish a persistent identifier and manufacturer-associated identity record.
2. **Registry:** maintain a CKB record of registered Battery IDs and prevent duplicate entries.
3. **Battery passport:** track the current lifecycle state and a hash-linked sequence of events.
4. **Ownership:** use the CKB Cell Lock Script to authorize spending and ownership changes.
5. **User interface:** present battery identity, health indicators and lifecycle information in a straightforward dashboard.
6. **Future telemetry integration:** keep high-volume BMS measurements off-chain and use CKB for verifiable records or commitments where appropriate.

## What is implemented

| Area | Current implementation | Current status |
|---|---|---|
| Battery Identity | Rust CKB contract, identity data validation and manufacturer-input checks | Implemented; local tests pass; not deployed |
| Battery Registry | Rust CKB contract with registry creation, append, duplicate and immutability checks | Implemented; local tests pass; not deployed |
| Battery Passport | Rust data model and CKB Type Script for creation, Identity reference, lifecycle updates and destruction protection | Implemented; local tests pass; not deployed |
| Owner authorization | Tests using the standard CKB `secp256k1_blake160_sighash_all` Lock Script | Tested locally; not a substitute for a security audit |
| Web frontend | React + TypeScript + Vite dashboard and battery passport UI | Implemented; local build and lint pass |
| Backend/API | Integration layer is planned; live API connection is not yet verified | Pending |
| CKB Testnet | No EVPass contract deployment or live application connection has been verified | Pending |
| BMS data | UI uses illustrative values; no live vehicle/BMS feed is connected | Pending |

## Architecture

### Current implementation

```text
React + TypeScript frontend
        |
        | sample / illustrative data
        v
EVPass dashboard and Battery Passport UI

Rust CKB contracts
  ├── Battery Identity
  ├── Battery Registry
  └── Battery Passport
        |
        | compiled and tested locally
        v
CKB-VM-compatible RISC-V binaries
```

The frontend and contracts are currently separate implementation areas. A live API/CKB connection has not yet been completed.

### Target integration architecture

```text
EVPass React frontend
        |
        v
Backend / application API
        |
        +---- CKB SDK / RPC client
        |          |
        |          v
        |      CKB Network
        |       ├── Battery Identity Cells
        |       ├── Battery Registry Cell
        |       └── Battery Passport Cells
        |
        +---- Off-chain battery / BMS data services
```

The backend/API and Testnet integration shown above describe the intended architecture, not functionality already delivered.

## Smart contracts

The contracts are located in `blockchain/contracts/`. Each contract has its own Cargo project and tests.

### 1. Battery Identity

Path: `blockchain/contracts/battery-identity/`

The Battery Identity contract validates the identity data and constrains changes to an existing identity. The current tests cover valid identity data, invalid or missing fields, manufacturer-input requirements, preservation on update, rejection of modified identity data and rejection of destruction.

### 2. Battery Registry

Path: `blockchain/contracts/battery-registry/`

The Battery Registry contract maintains registered Battery IDs. Its integration tests cover creating an empty registry, appending a new Battery ID, rejecting duplicates, rejecting modifications to existing IDs and rejecting registry destruction.

### 3. Battery Passport

Path: `blockchain/contracts/battery-passport/`

The Passport implementation includes:

- parsing and encoding the Passport cell data;
- genesis Passport validation;
- Battery ID immutability;
- sequential lifecycle-event numbering;
- previous-event hash linkage;
- lifecycle-transition validation;
- reference checks against a Battery Identity Cell during Passport creation;
- manufacturer authorization checks during creation;
- Passport destruction protection; and
- tests using the standard CKB secp256k1 sighash-all Lock Script for owner authorization and ownership-transfer scenarios.

**Authorization model:** the Passport Type Script validates Passport state and transitions. Spending authorization is enforced by the Cell Lock Script. The Passport tests include standard CKB signature-lock scenarios; the tests do not amount to a formal security audit.

## Battery Passport data model

The current Passport data format is **106 bytes**:

| Field | Size | Description |
|---|---:|---|
| Version | 1 byte | Data format version (`1`) |
| Battery ID | 32 bytes | Links the Passport to a battery identity |
| Event sequence | 8 bytes | Unsigned little-endian sequence number |
| Lifecycle state | 1 byte | Current lifecycle state code |
| Event hash | 32 bytes | Commitment to the current lifecycle event |
| Previous event hash | 32 bytes | Hash link to the preceding event |
| **Total** | **106 bytes** | |

Lifecycle state codes:

| Code | State |
|---:|---|
| 0 | Registered |
| 1 | Active |
| 2 | Maintenance |
| 3 | Retired |
| 4 | Recycled |

The transition rules are implemented in `blockchain/contracts/battery-passport/src/lib.rs`. The event payload itself is not stored in this 106-byte structure; the structure stores an event hash and its previous hash.

## Frontend

Path: `frontend/`

The frontend is a React + TypeScript application built with Vite. The current UI provides a simplified EV battery dashboard and Battery Passport presentation. It includes illustrative fleet figures, battery inventory information, SOC/SOH indicators, lifecycle activity and CKB status messaging.

**Data warning:** battery values and blockchain status shown in the current UI are sample/demo information. SOC and SOH are not live BMS measurements. Identity, Registry and Passport statuses must not be presented as on-chain verified until the corresponding contracts have been deployed and the application has queried and validated the relevant CKB cells.

See [`frontend/README.md`](frontend/README.md) for frontend-specific setup and commands.

## Repository structure

```text
EVPass/
├── automotive/                  # Automotive-domain project material
├── backend/                     # Backend/API work area; live integration pending
├── blockchain/
│   └── contracts/
│       ├── battery-identity/    # Battery Identity CKB contract and tests
│       ├── battery-registry/    # Battery Registry CKB contract and tests
│       └── battery-passport/    # Battery Passport CKB contract and tests
├── docs/                        # Project documentation
├── frontend/                    # React + TypeScript + Vite application
├── tests/                       # Project-level test area
└── README.md
```

## Development setup

### Frontend prerequisites

- Node.js compatible with the Vite version in `frontend/package.json`
- pnpm

Install and run the frontend:

```powershell
cd frontend
pnpm install
pnpm dev
```

Vite prints the local development URL in the terminal (normally `http://localhost:5173/`).

Build and lint:

```powershell
pnpm build
pnpm lint
```

### CKB contract prerequisites

- Rust and Cargo
- Rust target `riscv64imac-unknown-none-elf`
- LLVM/Clang for the `ckb-std` C build requirements
- Windows PowerShell users may need to configure `CLANG` and the RISC-V atomic workaround used in this development environment

Install the target if it is not already installed:

```powershell
rustup target add riscv64imac-unknown-none-elf
```

Example environment setup used for the CKB contracts on Windows:

```powershell
$ClangDir = "C:\Program Files\LLVM\bin"
$env:Path = "$ClangDir;$env:Path"
$env:CLANG = "$ClangDir\clang.exe"
$env:RUSTFLAGS = "-C passes=lower-atomic"
```

## Build and test

Run tests from each contract directory.

```powershell
cd blockchain/contracts/battery-identity
cargo test -- --nocapture

cd ..\battery-registry
cargo test -- --nocapture

cd ..\battery-passport
cargo test -- --nocapture
```

Example Passport RISC-V release build:

```powershell
cd blockchain/contracts/battery-passport
cargo build --release --target riscv64imac-unknown-none-elf --features ckb-vm --bin battery-passport
```

The other contracts have their own `Cargo.toml` and build configuration. Use the binary name and features declared in each manifest.

## Verification results

The following results were recorded in the project evidence files during local development:

| Contract / test group | Passing tests |
|---|---:|
| Battery Identity | 14 (7 unit + 7 integration) |
| Battery Registry | 5 integration |
| Battery Passport data model | 12 |
| Battery Passport CKB-VM integration | 7 |
| Battery Passport owner-signature scenarios | 6 |
| Battery Passport bundled system-script probe | 1 |
| **Total recorded passing tests** | **45** |

Battery Passport's recorded full test run reports **26 passed and 0 failed**. The Passport release build for `riscv64imac-unknown-none-elf` completed successfully; the recorded build emitted two non-blocking `native-simulator` configuration warnings from the `ckb_std::entry!` macro.

Evidence files:

- `blockchain/contracts/battery-identity/evidence-identity-tests.log`
- `blockchain/contracts/battery-registry/evidence-registry-tests.log`
- `blockchain/contracts/battery-passport/evidence-passport-tests.log`
- `blockchain/contracts/battery-passport/evidence-passport-build.log`

These are local build/test results. They do **not** prove Testnet deployment, live network operation, production readiness or completion of an independent security audit.

## Security and data considerations

- Do not put private keys, seed phrases or secrets in source code, README files, logs or Git commits.
- Use test-only keys for local integration tests. Never reuse them for real assets.
- Keep high-volume or sensitive BMS telemetry off-chain unless there is a specific, reviewed reason to publish it. CKB can store identifiers, state and cryptographic commitments while detailed data remains in an application data service.
- Treat UI demo values as illustrative, not as certified battery measurements.
- Verify deployed script code hashes, script arguments, cell dependencies and transaction results before describing a record as on-chain verified.
- Passing tests are not a substitute for independent smart-contract review, threat modelling or a security audit.

## Roadmap

- [x] Implement Battery Identity contract and local tests.
- [x] Implement Battery Registry contract and local tests.
- [x] Implement Battery Passport data model and lifecycle Type Script.
- [x] Add CKB-VM integration tests for Passport creation, identity reference, lifecycle updates and destruction protection.
- [x] Add standard CKB owner-signature and ownership-transfer test scenarios.
- [x] Build the React + TypeScript frontend dashboard.
- [ ] Implement backend/API integration.
- [ ] Connect the application to CKB Testnet and display verified network status.
- [ ] Deploy Battery Identity, Battery Registry and Battery Passport contracts to Testnet.
- [ ] Query Registry, Identity and Passport cells from the application.
- [ ] Implement and test application transaction flows for registration, Passport creation, lifecycle updates and ownership transfer.
- [ ] Connect simulated BMS data and clearly distinguish it from verified on-chain information.
- [ ] Complete end-to-end Testnet testing and security review.

## Contributing

Contributions, issue reports and technical feedback are welcome. For code changes:

1. Create a feature branch from `develop`.
2. Keep changes scoped to a clear feature or fix.
3. Run the relevant contract tests or frontend checks.
4. Include reproducible test evidence where appropriate.
5. Open a pull request targeting `develop`.

Do not commit private keys, credentials, local build output or unreviewed production secrets.

## License

MIT. See the repository's license file when available.
