# EVPass — Battery Passport Concept

## 1. Purpose

An EV Battery Passport is a digital record that identifies an EV battery and tracks its lifecycle from manufacturing to recycling.

EVPass uses Nervos CKB to provide verifiable battery identity, ownership and lifecycle records.

## 2. Automotive Terminology

| Term | Definition |
|---|---|
| BMS | Battery Management System |
| SOC | State of Charge (%) |
| SOH | State of Health (%) |
| SOE | State of Energy |
| SOF | State of Function |
| DTC | Diagnostic Trouble Code |
| Cycle Count | Equivalent full charge/discharge cycles |
| C-rate | Charging/discharging current relative to battery capacity |
| LFP | Lithium Iron Phosphate chemistry |
| NMC | Nickel Manganese Cobalt chemistry |
| Thermal Management | Battery temperature control |

## 3. Battery Passport Information

- Battery manufacturer and model
- Battery serial number and chemistry
- Rated capacity and manufacture date
- Battery ownership
- SOC and SOH records
- Charging and discharging history
- Temperature and diagnostic records
- Maintenance and repair history
- Replacement and recycling records

## 4. Project Stakeholders

| Stakeholder | Responsibility |
|---|---|
| Manufacturer | Creates and certifies battery identity |
| Vehicle Owner | Controls the Battery Passport |
| BMS | Generates battery operating data |
| Service Center | Provides maintenance attestations |
| EVPass Backend | Stores and verifies off-chain records |
| Nervos CKB | Verifies ownership and on-chain commitments |

## 5. Battery Lifecycle

1. Manufacturing and battery registration
2. Vehicle integration
3. Battery operation and charging
4. Maintenance and diagnostics
5. Ownership transfer
6. Battery retirement
7. Second-life application or recycling

## 6. EVPass and Nervos CKB

| Information | Implementation |
|---|---|
| Battery Identity | Battery Identity Cell |
| Passport Ownership | CKB Lock Script |
| Passport State | Battery Passport Cell |
| Lifecycle Events | Event commitments on CKB |
| Detailed Telemetry | Off-chain database |
| Data Authenticity | Digital signatures and hashes |
| History Verification | CKB transactions and Scripts |

## 7. Data Storage Strategy

Raw BMS telemetry remains off-chain.

Selected lifecycle events are hashed and committed to CKB.

This reduces on-chain storage while allowing records to be independently verified.

## 8. Initial Project Scope

- One simulated EV battery
- One manufacturer
- One authorized service center
- One vehicle owner
- CKB Testnet
- Simulated BMS data

## 9. Regulatory Consideration

EVPass is a technical prototype, not automatically a legally compliant Battery Passport. Regulatory requirements, including the EU Battery Regulation, require separate assessment and implementation.

## 10. Project Objective

Build an integrated automotive and blockchain prototype that demonstrates verifiable EV battery identity, ownership and lifecycle history using Nervos CKB.