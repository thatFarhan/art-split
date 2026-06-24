# ArtSplit: Collective Royalty Splitter

**ArtSplit** - A blockchain-powered community platform built on the **Stellar Network** using **Soroban Smart Contracts**. This project aims to automate creative collaborations by instantly splitting art sales revenues among creators in real-time.

---

## 📌 Problem Statement
Distributing fractional royalties and licensing gains among collaborating digital artists is complex and slow.

Currently, this issue faces several hurdles:
1. **Complex Splits:** Split accounting for multi-creator tracks takes weeks of manual work.
2. **Payment Delays:** Agencies delay royalty payouts, causing artist cash shortages.
3. **Lack of Auditing:** Artists lack access to transparent licensing registries.

## 🚀 Urgency
Creative output is increasingly collaborative. Instant, real-time royalty splits upon artwork sales remove financial friction.
* **Real-Time Payouts:** Revenue splits execute immediately upon purchase transactions.
* **Hardcoded Splits:** Smart contracts guarantee creators receive their exact agreed percentage.

## ✨ Key Features
* **Split Registry:** Hardcodes creator shares inside the smart contract.
* **Real-Time Distributions:** Revenue split executes automatically on purchase.
* **Transparency:** Complete auditable history of artist payouts.

---

## 🛠 Technical Stack
* **Blockchain:** Stellar Network
* **Smart Contract Engine:** Soroban
* **Language:** Rust
* **Development Environment:** Soroban CLI / Rust toolchain

## 📋 Smart Contract Overview
The contract handles creative collaborations and automated royalty distributions:
1. `get_artworks()`: Fetch registered collaborative artworks.
2. `register_artwork(creator, title, shares)`: Register a collaborative artwork with predefined artist splits.
3. `split_royalty(caller, artwork_id, total_royalty)`: Process artwork payments and split revenues among collaborators.

---

## 💡 Future Roadmap
- [ ] **Music Distro Integrations:** Connect royalty splitters directly to digital distribution outlets.
- [ ] **Dynamic Licensing Terms:** Allow artists to set complex, time-based licensing options on-chain.
- [ ] **Creator DAOs:** Let artistic collectives manage IP rights and branding funds collectively.

---
## Screenshots
<img width="1920" height="1080" alt="image" src="screenshot.png" />

---
Stellar ID: GWJFKVINMIMXFUAOYC4TD3TGCBAXUTXYJAQICQCNPOLOC3BIDM2TA6IB
*Developed for the Stellar Community and the advancement of Decentralized Social Economies.*
