# Project Title

Stellar Voting System – A DAO Governance Voting Smart Contract on Stellar

## Project Vision

This project demonstrates **DAO governance voting on the Stellar blockchain** using Soroban smart contracts. It provides:
- How to write a Soroban smart contract in Rust for governance
- How to manage persistent storage for votes and vote tracking
- How to handle user authentication and authorization in smart contracts
- How to deploy and interact with governance contracts on Stellar Testnet

The goal is to provide a working example that token holders can use for decentralized governance decisions.

---

## Description

A Soroban smart contract for decentralized governance voting on Stellar Testnet. The contract allows an admin to create votes with multiple options, and token holders to cast their votes. Each address can vote once per vote, and results can be retrieved at any time.

---

## Features

### 1. Admin-Controlled Vote Creation
- Admin creates votes with a question and multiple options
- Each vote has a close time after which no more votes are accepted
- Votes can be queried for results at any time

### 2. One Vote Per Address
- Each address can only cast one vote per vote ID
- On-chain tracking of voters to prevent double voting
- Voter authentication required via require_auth

### 3. Vote Results
- Anyone can query the current vote results
- Results include vote counts per option and whether the vote is closed
- Real-time vote counting as votes are cast

### 4. On-chain Transparency
- All votes and results stored permanently on blockchain
- Anyone can verify vote history and results

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CAGAYQ37II73RDUCKXSZW3KNLXU5MGMNHVZGSHYICYLLTCNCBOV263NB](https://stellar.expert/explorer/testnet/tx/6002ce2c3d816bb413182d697a3aade3336b6cf835c330ba5b468262c601612a)

![screenshot](https://i.ibb.co/S4kyvR9Z/image.png)

---

## Future Scopes

### 1. Token-Weighted Voting
- Weight votes based on token holdings
- Integrate with Stellar token contracts

### 2. Delegated Voting
- Allow token holders to delegate their vote to another address

### 3. Proposal System
- Add proposal creation with description and voting period
- Automatic proposal execution after approval

### 4. Multi-Sig Admin
- Replace single admin with multi-signature governance

### 5. Frontend dApp
- Build a simple web interface using React or plain HTML/JS for easier voting

### 6. Vote Delegation with Expiry
- Add time-limited delegation for more flexible governance

---

## Profile

- **Name:** :d23930249
