# vintage_wine

## Project Title
vintage_wine

## Project Description
Fine wine is one of the most counterfeited luxury goods in the world: fake labels, refilled bottles, and forged provenance papers cost collectors and auctions billions of dollars every year. `vintage_wine` is a Soroban smart contract that puts a bottle's life story on the Stellar blockchain. When a case leaves the vineyard, the winery registers it on-chain with a unique serial, the varietal and the vintage year. Every cellar that subsequently stores the bottle adds an attested storage event, and every private sale between collectors is recorded as a transfer. Before a buyer hands over money, they can call `is_authentic` and `verify` to confirm the bottle exists, has a non-trivial provenance trail, and has not been flagged as counterfeit by the original vineyard.

## Project Vision
Our long-term vision is to make on-chain provenance as natural for a bottle of wine as a certificate is for a diamond. We want vineyards, negociants, fine-wine cellars, auction houses and end collectors to all share a single, tamper-evident ledger for every bottle they touch — turning a notoriously opaque supply chain into a transparent, queryable record that anyone can audit with a Stellar wallet.

## Key Features
- **Bottle registration (`register_bottle`)** — the original vineyard signs a transaction to mint an on-chain record containing the varietal, vintage year, bottle count and unique serial.
- **Attested storage events (`record_storage`)** — a cellar cryptographically attests to the conditions (humidity, temperature, light) under which a bottle is kept; the count of events forms a "provenance depth" metric.
- **Provenance-tracked transfers (`transfer_bottle`)** — sales between collectors update the current owner and append a transfer event, while refusing to move bottles that have been flagged as counterfeit.
- **Buyer verification (`verify`, `is_authentic`)** — anyone can read the number of attested storage events and check whether the original vineyard has flagged the serial, before paying.
- **Counterfeit flagging (`flag_counterfeit`)** — the original vineyard can revoke trust in a serial, permanently blocking future transfers of that bottle.
- **Read APIs (`get_vintage`, `get_bottle`, `get_storage_event`, `get_transfer_event`, `list_serials`)** — off-chain indexers and front-ends can walk the full registry without guessing serials.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** supply_chain dApp — see `contracts/vintage_wine/src/lib.rs` for the full vintage_wine business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CAUQBAQMOEUTVA5GSPM4D6347RZUNOUJIYRQO5MLUPREPMC36LRCVPZY`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/96ba935574aa9ea7d3e3ae541adf66547a301d5996d34d1688467c21b45eeb4e`


## Future Scope
- **Tokenised bottles as NFTs** — wrap each `serial` as a Soulbound-style NFT using Stellar's SAC so that ownership can be transferred atomically with payment in XLM or a stable token.
- **Real price settlement** — integrate with the Stellar built-in DEX or a payment stream to actually move funds from buyer to seller inside `transfer_bottle`, with optional escrow for auction use cases.
- **IoT / oracle attestations** — allow trusted oracles (humidity / temperature sensors inside a real cellar) to call `record_storage` automatically, replacing manual cellar entry.
- **Reputation system for cellars** — track how many storage events each cellar address has recorded, weighted by collector ratings, so buyers can see who they trust.
- **Insurance and lending** — let collectors use an authentic bottle as collateral by reading `is_authentic` from a separate lending contract, unlocking DeFi use cases against physical wine inventory.
- **Cross-chain bridge** — mirror the registry to a wider art-and-collectibles chain so auction houses outside Stellar can still verify a bottle's history.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `vintage_wine` (supply_chain)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
