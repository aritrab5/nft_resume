# 🪪 NFT Resume (Soroban Smart Contract)

## 📌 Project Description
<img width="1918" height="902" alt="image" src="https://github.com/user-attachments/assets/ebb61d69-7a89-407f-a03f-4fbb4846bcfe" />


NFT Resume is a decentralized application built on the Stellar Soroban smart contract platform that allows users to mint their professional resumes as unique NFTs. Each resume is securely stored on-chain and linked to a verifiable wallet address, ensuring authenticity and ownership.

## 🚀 What it does

This project transforms traditional resumes into blockchain-based digital assets (NFTs). Users can mint, own, and share their resumes as verifiable credentials that cannot be altered by unauthorized parties.

Each NFT contains structured resume data such as:

* Name
* Skills
* Work Experience
* Portfolio links

## ✨ Features

* 🪙 **NFT-Based Resume** – Each resume is minted as a unique token
* 🔐 **Ownership Control** – Only the owner can mint or transfer their NFT
* 📄 **On-Chain Data Storage** – Resume details stored securely on Stellar blockchain
* 🔍 **Public Verification** – Anyone can verify resume authenticity
* 🔄 **Transferable Identity** – Resume NFTs can be transferred between wallets
* 📊 **Token Tracking** – Each resume has a unique token ID

## 🛠️ Tech Stack

* Stellar Soroban Smart Contracts
* Rust (soroban-sdk)
* Stellar CLI

## 📦 Smart Contract Functions

* `mint(to, resume)` → Mint a new NFT Resume
* `get_resume(token_id)` → Fetch resume data
* `owner_of(token_id)` → Get NFT owner
* `transfer(from, to, token_id)` → Transfer ownership

## 🔗 Deployed Smart Contract Link

NFT Resume: http://stellar.expert/explorer/testnet/contract/CC5H3GW2FRISQOTNLOB34DMN3FSBQ4HAL3KRTZORTMVOCLA52NE2DDBE

## 📖 Future Improvements

* Add metadata standard compatibility (SEP standards)
* Support for images and certificates
* Resume versioning system
* Frontend UI (Web or Mobile App)
* Integration with hiring platforms

## 👨‍💻 Author

Developed as a Web3 project using Stellar Soroban 🚀
