# EVPass — Project Timeline & Progress

## Project Overview

EVPass is an open-source prototype for verifiable EV Battery Identity and Lifecycle Passports built on Nervos CKB.

The project follows a six-week development roadmap covering smart contracts, blockchain integration, backend services, frontend development, battery monitoring, and end-to-end validation.

## Weekly Progress Summary

| Week | Development Focus | Status |
|---|---|---|
| Week 1 | Project Foundation & Core Smart Contracts | Completed |
| Week 2 | CKB Testnet Integration & Contract Deployment | Planned |
| Week 3 | Backend & Blockchain API Development | Planned |
| Week 4 | Frontend & Blockchain Integration | Planned |
| Week 5 | BMS Integration & Battery Monitoring | Planned |
| Week 6 | End-to-End Testing & Final Demonstration | Planned |

---

## Week 1 — Project Foundation & Core Smart Contracts

**Status: Completed**

### Objectives
- Establish the EVPass repository and development workflow.
- Implement the core Battery Identity, Registry, and Passport contracts.
- Develop the initial React frontend.
- Establish project documentation.

### Deliverables

**Blockchain**
- Battery Identity contract.
- Battery Registry contract.
- Battery Passport contract.
- Battery identity and registry validation.
- Passport lifecycle and event validation.
- Owner signature and ownership-transfer authorization tests.

**Frontend**
- React + TypeScript + Vite application.
- EVPass Dashboard.
- Battery inventory interface.
- Battery Passport interface.

**Documentation**
- Main project README.
- Frontend README.
- Weekly project roadmap.

### Verification Evidence

| Component | Result |
|---|---|
| Battery Identity & Registry | 19 tests passed |
| Battery Passport | 26 tests passed |
| Total contract tests | 45 passed |
| Passport RISC-V release build | Successful |
| Frontend production build | Successful |
| Frontend ESLint | Successful |

### Completion Criteria
Core contract implementation, local verification, initial frontend, and project documentation completed.

Note: Contracts have not yet been deployed to CKB Testnet.

---

## Week 2 — CKB Testnet Integration & Contract Deployment

**Status: Planned**

### Objectives
- Establish connectivity to CKB PUDGE Testnet.
- Integrate the CCC SDK.
- Prepare and deploy the EVPass smart contracts.

### Tasks
- Configure CKB Testnet RPC connectivity.
- Retrieve the latest block height.
- Implement the CKB client service.
- Verify contract deployment compatibility.
- Prepare deployment transactions.
- Deploy Battery Identity.
- Deploy Battery Registry.
- Deploy Battery Passport.
- Record Type Script hashes and deployment transaction details.

### Deliverables
- Working CKB Testnet connection.
- Deployed EVPass contracts.
- Verified deployment records.

### Completion Criteria
All three contract deployments are confirmed on Testnet and their script identifiers are documented.

---

## Week 3 — Backend & Blockchain API Development

**Status: Planned**

### Objectives
Develop backend services to retrieve and process EVPass blockchain data.

### Tasks
- Establish backend API architecture.
- Integrate CKB RPC and CCC.
- Query Battery Registry Cells.
- Retrieve Battery Identity information.
- Retrieve Battery Passport information.
- Implement lifecycle and ownership queries.
- Add API validation and error handling.

### Deliverables
- Backend API services.
- Blockchain data retrieval.
- Battery information endpoints.

### Completion Criteria
Backend services can retrieve and validate actual EVPass records from CKB Testnet.

---

## Week 4 — Frontend & Blockchain Integration

**Status: Planned**

### Objectives
Connect the EVPass frontend to the backend and display real blockchain data.

### Tasks
- Connect Dashboard to backend APIs.
- Replace demonstration battery records.
- Display registered Battery IDs.
- Display Battery Identity information.
- Display Battery Passport details.
- Display ownership and lifecycle history.
- Implement transaction status indicators.

### Deliverables
- Blockchain-connected Dashboard.
- Battery Passport interface using real data.
- Integrated frontend and backend.

### Completion Criteria
The frontend can retrieve and display verified Testnet battery records.

---

## Week 5 — BMS Integration & Battery Monitoring

**Status: Planned**

### Objectives
Integrate battery monitoring information into the EVPass application.

### Tasks
- Implement simulated BMS data.
- Integrate State of Charge (SOC).
- Integrate State of Health (SOH).
- Track battery temperature.
- Record charging and maintenance events.
- Implement battery health history.
- Connect relevant lifecycle event commitments to Passport records.

### Deliverables
- BMS simulation service.
- Battery monitoring dashboard.
- Battery health and maintenance history.

### Completion Criteria
Simulated BMS information is available in EVPass, with relevant lifecycle commitments linked to the Passport.

High-frequency telemetry remains off-chain; CKB stores relevant verifiable commitments.

---

## Week 6 — End-to-End Testing & Final Demonstration

**Status: Planned**

### Objectives
Validate the complete EVPass application.

### Tasks
- Test battery registration.
- Test Battery Identity verification.
- Test Passport creation.
- Test lifecycle updates.
- Test ownership transfers.
- Verify transaction results on CKB Testnet.
- Perform integration and security testing.
- Refine the frontend.
- Complete technical documentation.
- Prepare the final demonstration.

### Deliverables
- Integrated EVPass Testnet prototype.
- End-to-end test evidence.
- Final technical documentation.
- Project demonstration.

### Completion Criteria
The principal EVPass workflows operate successfully and have documented verification evidence.

---

## Progress Management

Each week must be tracked using the following information:

| Tracking Item | Description |
|---|---|
| Planned objectives | Tasks defined for the week |
| Actual achievements | Work demonstrably completed |
| Deliverables | Code, contracts, APIs, or UI |
| Verification | Build results and test evidence |
| Git history | Commit and Pull Request references |
| Blockers | Unresolved technical issues |
| Next steps | Objectives for the following week |

### Status Definitions

- **Planned:** Work has not started.
- **In Progress:** Implementation is underway.
- **Blocked:** Progress depends on an unresolved issue.
- **Completed:** Deliverables and required verification evidence are available.

Only verified work should be marked as completed.

---

## Project Completion Goal

At the end of Week 6, EVPass aims to demonstrate:

1. Verifiable Battery Identity.
2. Battery Registry on Nervos CKB.
3. Owner-controlled Battery Passport.
4. Verifiable battery lifecycle history.
5. Blockchain-connected web application.
6. Simulated BMS monitoring.
7. End-to-end workflows on CKB Testnet.

**EVPass — Verifiable EV Battery Identity and Lifecycle Passport on Nervos CKB.**