# EVPass Frontend

The EVPass frontend is a React + TypeScript web application built with Vite. It provides the current prototype interface for viewing an EV battery fleet and its Battery Passport information.

> **Current data status:** The dashboard uses sample/demo data. Live CKB queries, deployed EVPass contract verification, backend APIs and live BMS telemetry are not connected yet. Do not treat displayed SOC, SOH, battery status or blockchain status as verified production data.

## Features in the current prototype

- EV battery fleet overview and summary metrics.
- Battery inventory with illustrative battery information.
- SOC and SOH indicators using sample values.
- Battery Passport presentation with identity, specification, health, ownership and lifecycle sections.
- CKB status messaging that distinguishes demo/not-connected status from verified on-chain data.

The frontend is a UI prototype at this stage. Backend integration, live CKB cell queries and transaction submission are planned work.

## Technology

- React
- TypeScript
- Vite
- Lucide React icons
- ESLint
- pnpm

Exact dependency versions are maintained in `package.json` and `pnpm-lock.yaml`.

## Requirements

- Node.js version compatible with the Vite version declared in `package.json`.
- pnpm.

## Install

From the repository root:

```powershell
cd frontend
pnpm install
```

## Run the development server

```powershell
pnpm dev
```

Open the local URL printed by Vite in the terminal. The default is usually `http://localhost:5173/`.

## Production build

```powershell
pnpm build
```

This runs the TypeScript project build and creates the production bundle in `dist/`.

## Lint

```powershell
pnpm lint
```

## Preview the production build

```powershell
pnpm preview
```

## Current source layout

```text
frontend/
├── public/             # Public static assets
├── src/
│   ├── assets/         # Images and static assets
│   ├── App.tsx         # Main application UI
│   ├── App.css         # Application styles
│   ├── index.css       # Global styles
│   └── main.tsx        # React entry point
├── index.html
├── package.json
├── pnpm-lock.yaml
├── tsconfig*.json
└── vite.config.ts
```

## Planned integration

The intended integration path is:

```text
React frontend
      |
      v
EVPass backend / application API
      |
      +---- CKB SDK and RPC
      |        ├── Battery Registry queries
      |        ├── Battery Identity verification
      |        └── Battery Passport queries and transactions
      |
      +---- Off-chain battery / BMS data service
```

The sequence planned for implementation is:

1. Add a backend/API client and explicit loading/error states.
2. Connect to CKB Testnet and display the real network/tip status.
3. Query Battery Registry cells and list registered Battery IDs.
4. Resolve and verify associated Battery Identity cells.
5. Resolve Battery Passport cells and display lifecycle/ownership data.
6. Add wallet/transaction signing and submission flows.
7. Integrate simulated BMS readings, clearly labelled as off-chain data.

Until the contracts are deployed and their script hashes, arguments and cells are verified on the target network, the UI must continue to identify blockchain information as demo or not connected.
