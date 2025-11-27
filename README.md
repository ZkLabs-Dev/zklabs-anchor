# zklabs-anchor

Anchor workspace with three programs:
- zkbound
- zkvaults
- zknft

This repository contains minimal, deployable Anchor programs for demonstration.
Replace program IDs in Anchor.toml before deploying.

Build & deploy (local):
```bash
# build
anchor build

# deploy to devnet (ensure wallet and cluster)
anchor deploy --provider.cluster devnet
```

Tests:
```bash
# from repo root
npm install
anchor test --skip-deploy
```
