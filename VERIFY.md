# Contract Verification

The contracts in this repository are deployed on Stellar mainnet. Anyone can verify
that the deployed bytecode matches this source code by rebuilding from source and
comparing the WASM hash.

## Requirements

- Docker

## Build from source

```bash
docker run --rm \
  -v "$(pwd)":/workspace \
  -w /workspace \
  <PUBLIC_DOCKER_IMAGE> \
  stellar contract build --locked
```

The compiled WASM will be at:
```
target/wasm32v1-none/release/dummy.wasm
```

## Verify against mainnet

```bash
# 1. Compute the hash of the locally built WASM
sha256sum target/wasm32v1-none/release/dummy.wasm

# 2. Fetch the deployed WASM from mainnet
stellar contract fetch \
  --id <CONTRACT_ID> \
  --rpc-url https://mainnet.sorobanrpc.com \
  --network-passphrase 'Public Global Stellar Network ; September 2015' \
  -o fetched.wasm

# 3. Compare — hashes must match
sha256sum fetched.wasm
```

## Deployed contracts

| Contract | Address | WASM SHA256 |
|----------|---------|-------------|
| Dummy    | TBD     | TBD         |

## Build environment

| Component    | Version  |
|-------------|----------|
| Rust        | 1.90.0   |
| Stellar CLI | 25.1.0   |
| Soroban SDK | 25.1.1   |
| Target      | wasm32v1-none |
